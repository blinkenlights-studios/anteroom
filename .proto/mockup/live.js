// Delivery is the last route receipt. Later evidence takes precedence on screen.
function deliveryLabel(entry) {
  if (entry.answered || entry.answer || entry.presidentAnswer !== undefined) return 'answered';
  if (entry.pickedUp) return 'read';
  return ({queued:'waiting to deliver',rung:'notified','picked up':'read',inbox:'waiting on you'})[entry.delivery] || entry.delivery;
}

// Inserted only by the loopback server. Reuse the round 4 frames and UI helpers.
function startLive() {
  document.body.classList.add('core');
  document.title = 'Anteroom · Local core';
  $('#title').innerHTML = brand + '<small>Local core</small>';
  $('.utils').innerHTML = '<span class="stat" role="status">Connecting…</span>';
  setLayout(innerWidth < 1022 ? 'phone' : 'mac');
  if (location.hash) {
    sessionStorage.setItem('launch', location.hash.slice(1));
    history.replaceState(null, '', '/');
  }
  const token = sessionStorage.getItem('launch');
  const mock = '<span class="mock">mock</span>';
  const source = id => ({ infinitary:'Infinitary', hermes:'Hermes', inbox:'Anteroom', sample:'Sample' })[id] || 'Anteroom';
  const identity = row => JSON.stringify([row.key, row.revision]);
  const deadline = date => new Date(date).toLocaleString('en-US', {
    month:'short', day:'numeric', year:'numeric', hour:'numeric', minute:'2-digit', timeZoneName:'short'
  });
  const drafts = new Map();
  let data, asks, notes, current, review, pending, receipt, warning, offline, polling, lastView;
  let tab = 'agents', goalId = '', mode = 'List', kind = 'All', selected, sheet = false;

  let taskKey = '', showExpired = false;
  const expanded = new Set();

  async function api(request) {
    const response = await fetch('/api', {
      method:'POST', headers:{ Authorization:'Bearer ' + token, 'Content-Type':'application/json' },
      body:JSON.stringify(request)
    });
    if (response.status === 403) return {error:'Reopen the launch URL.'};
    if (!response.ok) throw Error('Core unavailable');
    return response.json();
  }

  function navBar(phone) {
    const count = asks.length ? `<span class="navcount">${asks.length}</span>` : '';
    const nav = `<nav class="nav">${Object.entries(tabs).map(([key,label]) =>
      `<button data-action="go" data-key="${key}" ${tab === key ? 'aria-current="page"' : ''}>
        ${icon(key)}${label}${key === 'agents' ? '' : key === 'inbox' ? count : mock}
      </button>`).join('')}</nav>`;
    return phone ? nav + homeBar :
      `<div class="macbar"><div class="lights"><i></i><i></i><i></i></div><div class="brand">${brand}</div>
       ${nav}<div class="tools">${btn('mock',icon('plus')+' New task '+mock,'new')}</div></div>`;
  }

  function healthBar() {
    return `<div class="health">${Object.entries(data.sources).map(([id,state]) =>
      `<span class="stat ${state === 'fresh' ? '' : 'warn'}">${source(id)}${state === 'fresh' ? '' : ' · '+esc(state)}</span>`
    ).join('')}${glyph('refresh','refresh','Refresh')}</div>`;
  }

  const trouble = e => ['failed','blocked'].includes(e.delivery);
  const presidentAsk = a => a.key.source === 'inbox';

  function delivery(e) {
    const label = deliveryLabel(e);
    const issue = trouble(e) && label !== e.delivery ? badge(esc(e.delivery),'urgent') : '';
    return issue + badge(esc(label),['answered','read'].includes(label) ? 'ok' : trouble(e) ? 'urgent' : 'soft');
  }

  function waitingView() {
    const threads = [];
    for (const goal of data.goals) {
      const waiting = goal.messages.filter(e => e.waiting);
      if (!waiting.length) continue;
      const last = goal.messages.at(-1);
      const message = e => `<div class="stack dense">
        <div class="cluster spread">
          <strong>${e.waiting ? 'Waiting on '+esc(e.message.to.agent) : 'Last message from '+esc(e.message.from)}</strong>
          <div class="cluster">${delivery(e)}</div>
        </div>
        <p>${esc(e.message.body)}</p>
        ${e.routeError ? banner(esc(e.routeError)) : ''}
        ${e.presidentAnswer ? hint('President’s answer')+'<p>'+esc(e.presidentAnswer)+'</p>' : ''}
      </div>`;
      threads.push(`<article class="box stack">
        <div class="lineup spread"><h3>${esc(goal.goalId)}</h3>${link('goal','Goal thread '+icon('arrow'),goal.goalId)}</div>
        ${waiting.reverse().map(message).join('')}
        ${last.waiting ? '' : '<div class="rule"></div>'+message(last)}
      </article>`);
    }
    if (!threads.length) return detailsView();
    return `<div class="stack waiting">
      <div class="lineup spread"><h2>Nothing for you yet</h2>
        ${badge(threads.length+' thread'+(threads.length === 1 ? '' : 's')+' in progress','cyan')}</div>
      ${threads.join('')}
    </div>`;
  }

  const lanes = ['working','waiting','queued','done'];
  const timeLabel = value => new Date(value).toLocaleString('en-US', {
    month:'short', day:'numeric', hour:'numeric', minute:'2-digit'
  });
  const statusText = t => ({working:'Working',waiting:'Waiting',queued:'Queued',done:'Done'})[t.lane] +
    (t.activity && t.lane !== 'done' && t.activity !== 'running' ? ' · '+t.activity : '');
  const cardLink = row => pick('card',identity(row),'Infinitary',row.card.title,
    row.kind === 'note' ? 'Note' : 'Decision');

  function treeView(projects, active) {
    const branches = projects.map(p => {
      const open = expanded.has(p.key);
      const counts = lanes.filter(l => p.counts[l]).map(l => p.counts[l]+' '+l).join(' · ');
      const tasks = p.tasks.map(t => {
        const latest = t.lines[0];
        return `<button class="treeitem ${active === t ? 'active' : ''}" data-action="task" data-key="${esc(t.key)}">
          <span class="grow"><small class="taskstate"><i class="dot lane-${esc(t.lane)}"></i>${esc(t.key)} · ${esc(statusText(t))}</small>
          <strong>${esc(t.title || t.key)}</strong>
          <small class="snippet">${esc(latest?.text || (t.freshness === 'stale' ? 'Details unavailable' : 'No crew reports yet'))}</small></span>
          ${icon('right')}</button>`;
      }).join('');
      return `<div class="branch">
        <button class="projectrow" data-action="project" data-key="${esc(p.key)}" aria-expanded="${open}">
          ${icon(open ? 'down' : 'right')}<span class="grow"><strong><b>${esc(p.key)}</b> ${esc(p.name)}</strong>
            <small>${counts || 'No tasks'}</small>
            ${p.latestAt ? '<small>Latest · '+timeLabel(p.latestAt)+'</small>' : ''}</span></button>
        ${open ? '<div class="bough">'+(tasks || hint('No current or recent tasks.'))+'</div>' : ''}</div>`;
    }).join('');
    const expired = data.goals.filter(g => g.expired).length;
    const threads = data.goals.filter(g => !g.expired || showExpired).map(g => {
      const ask = asks.some(a => presidentAsk(a) && a.key.object === g.goalId);
      return pick('goal',g.goalId,'shield',g.goalId,
        (g.expired ? 'Expired · ' : '')+g.messages.length+' messages',g.goalId === goalId,
        ask ? badge('Needs you','warn') : '');
    }).join('');
    return `${data.work ? `<div class="treebar lineup spread">${sub('Projects')}${hint(projects.length)}</div>
       <div class="tree">${branches || hint('No projects available.')}</div>` : ''}
      ${data.goals.length ? `<div class="treebar lineup spread">${sub('Agent threads')}
        ${expired ? link('expired',showExpired ? 'Hide expired' : 'Show expired ('+expired+')') : ''}</div>
        <div class="stack dense">${threads || hint('No active threads.')}</div>` : ''}`;
  }

  function summary() {
    const row = [...asks,...notes].find(r => r.card && r.card.id === data.work?.chiefCardId);
    if (!data.work) return '';
    return `<div class="brief stack dense">
      <div class="lineup spread"><span class="sub cyan">${icon('star')} Latest summary</span>
        ${row ? link('card','Open card '+icon('arrow'),identity(row)) : ''}</div>
      ${row ? `<h3>${esc(row.card.title)}</h3><p class="snippet">${esc(row.card.body)}</p>` :
        hint('No open cards from your first mate.')}
    </div>`;
  }

  function taskView(t) {
    const related = [...asks,...notes].filter(r => r.card?.from === t.key);
    const lines = t.lines.map(line => `<article>
      <div class="lineup spread"><span class="sub cyan">${esc(line.kind)}</span>${hint(timeLabel(line.at))}</div>
      <p>${esc(line.text)}</p></article>`).join('');
    return `<section class="task stack">
      <div class="cluster spread"><span class="sub cyan">${esc(t.key)}</span>${badge(esc(statusText(t)),'cyan')}</div>
      <h2>${esc(t.title || t.key)}</h2>
      ${t.freshness !== 'fresh' ? banner('Task details are unavailable or out of date.') : ''}
      ${box(sub('Goal')+'<p>'+esc(t.goal || 'No goal supplied.')+'</p>'+
        (t.outcome ? sub('Outcome')+'<p>'+esc(t.outcome)+'</p>' : ''))}
      <div class="evidence">
        <div class="stack dense">${sub('Crew reports')}<div class="timeline">${lines || hint('No reports yet.')}</div></div>
        <div class="stack dense">${sub('Related cards')}${related.map(cardLink).join('') || hint('No open cards from this task.')}</div>
      </div>
    </section>`;
  }

  function timelineView(g) {
    const messages = g.messages.map(e => {
      const m = e.message;
      const ask = asks.find(a => a.askId === e.askId && presidentAsk(a));
      return `<article data-message="${esc(m.id)}" tabindex="-1">
        <div class="lineup spread"><strong>${esc(m.from)} ${icon('arrow')} ${esc(m.to.agent || m.to.goal)}</strong>
          <div class="cluster">${delivery(e)}</div></div>
        <div class="cluster"><span class="sub ${m.urgency === 'urgent' ? 'warn' : 'cyan'}">${esc(m.kind)}</span>
        ${hint('#'+esc(m.id))}
        ${m.replyTo ? link('jump','Reply to '+esc(m.replyTo),m.replyTo) : ''}
        ${e.answer ? link('jump','Answer · '+esc(e.answer),e.answer) : ''}</div>
        <p>${esc(m.body)}</p>${e.routeError ? banner(esc(e.routeError)) : ''}
        ${e.presidentAnswer !== undefined ? `<div class="report"><span class="sub ok">President’s answer</span><p>${esc(e.presidentAnswer)}</p></div>` :
          ask ? link('ask',(data.readOnly ? 'Open in Inbox ' : 'Answer in Inbox ')+icon('arrow'),identity(ask)) : ''}
      </article>`;
    }).join('');
    return `<div class="stack goalpage">
      <div class="lineup spread">${link('home',icon('back')+' Projects')}
        ${btn('mock',icon('pause')+' Pause delegation '+mock,'','',true)}</div>
      <div class="cluster">${badge('Chief · '+esc(g.chief),'cyan')}${hint('Members · '+esc([...new Set([g.chief,...g.members])].join(' · ')))}</div>
      <div class="timeline">${messages || hint('No messages yet.')}</div></div>`;
  }

  function agentsView(id) {
    const phone = id === 'phone';
    const goal = data.goals.find(g => g.goalId === goalId);
    const projects = data.work?.projects || [];
    const all = projects.flatMap(p => p.tasks);
    const selectedTask = all.find(t => t.key === taskKey);
    const task = selectedTask || (!phone && all[0]);
    const tree = treeView(projects,goal ? null : task);
    const side = `<div class="side trunk">${heading('mac','Agents')}<div class="scroll" data-scroll="tree">${tree}</div></div>`;
    const header = goal ? `<div class="sub cyan">${icon('shield')} Agent thread</div><h2>${esc(goal.goalId)}</h2>` :
      `<span class="orbit">${icon(data.work ? 'Infinitary' : 'agents')}</span><div class="grow"><div class="sub cyan">Chief</div>
       <div class="chiefname">${esc(data.work ? 'First mate' : data.chief || 'Agents')}</div></div>
       ${link('go','Inbox '+icon('arrow'),'inbox')}`;
    const scope = goal ? 'Until '+deadline(goal.until) : data.work ? 'Infinitary · All projects' : 'Anteroom';
    const view = goal ? timelineView(goal) :
      (data.work?.freshness === 'stale' ? banner('Project list unavailable or out of date.') : '') +
      (phone && task ? link('home',icon('back')+' Projects') : '') + summary() +
      (task ? taskView(task) : phone ? tree : hint('Select a task or agent thread.'));
    return split(id,true,side,`<section class="thread chiefpane pane">
      <div class="chiefhead lineup">${header}</div>
      <div class="scope cluster spread">${scope}${healthBar()}</div>
      <div class="scroll history" data-scroll="${goal ? 'goal-'+esc(goalId) : 'task-'+esc(task?.key || '')}">${view}</div>
    </section>`);
  }

  const inboxRows = () => kind === 'All' ? [...asks,...notes] : kind === 'Asks' ? asks : notes;
  const readOnly = 'read-only in this tracer';

  function cardDetails(row) {
    const c = row.card;
    const why = problem(row);
    return `<div class="detail-head">${avatar({source:'Infinitary'})}
        <div><strong>Infinitary</strong><span class="soft">${esc(c.from || c.id)}</span></div></div>
      <div class="context rule"><div class="eyebrow">${row.kind === 'note' ? 'FYI · Note' : 'Decision'}</div>
        <h2>${esc(c.title)}</h2><p>${esc(c.body)}</p></div>
      ${why ? banner(esc(why)) : ''}
      <div class="cardthread">${sub('Thread')}<p>${esc(c.thread || 'No replies yet.')}</p></div>
      <div class="actions">${c.actions.map(label => btn('readonly',esc(label),'','',true)).join('')}
        <div class="note">${icon('shield')}${readOnly}</div></div>`;
  }

  function problem(row) {
    if (offline) return 'Core unavailable';
    if (row.error || row.freshness !== 'fresh' || data.sources[row.key.source] !== 'fresh')
      return row.error || 'Stale source or expired offer';
    if (row.card || row.kind === 'note') return '';
    const d = row.detail;
    if (!d) return 'Detail unavailable';
    if (d.claimed) return 'Already claimed';
    if (Date.parse(d.ask.expiresAt) <= Date.now()) return 'Expired';
    if (!presidentAsk(row) || data.readOnly) return readOnly;
    return '';
  }

  function detailsView(row) {
    if (!row) return center('passed',kind === 'Notes' ? 'No notes' : 'No asks','Check source freshness above.');
    if (row.card) return cardDetails(row);
    const { key, detail } = row;
    const note = row.kind === 'note';
    const content = note ? row.note : detail?.ask;
    const why = problem(row);
    const head = `<div class="detail-head">${avatar({source:source(key.source)})}
      <div><strong>${source(key.source)}</strong><span class="soft">${esc(key.object)}</span></div>
      ${content?.expiresAt ? `<span class="clock">${icon('clock')}${deadline(content.expiresAt)}</span>` : ''}</div>
      <div class="context rule">
       <div class="eyebrow">${note ? 'FYI · Note' : key.source === 'inbox' ? 'President question' :
         content?.kind === 'permission' ? 'Command approval' : 'Card choice'}</div>
       <h2>${esc(content?.title || row.lastMessage || row.askId)}</h2>
       ${content?.kind === 'permission' ? `<pre>${esc(content.detail)}</pre>` :
         `<p>${esc(content?.detail ?? (why ? '' : 'Loading…'))}</p>`}
      </div>`;
    if (note) return head + (why ? banner(esc(why)) : '');
    const goal = data.goals.find(g => g.goalId === key.object && key.source === 'inbox');
    const thread = goal ? link('goal',icon('comment')+' Goal thread · '+esc(key.object),goal.goalId) : '';
    if (why || pending) return head + banner(esc(why || 'Waiting for the original receipt.')) +
      (drafts.get(selected) ? fields([['Your draft',drafts.get(selected)]]) : '') + thread;
    if (review) return head + fields([['Your answer', review.label],['Send to',source(key.source)+' · '+key.object]]) +
      `<div class="actions"><div class="pair">${btn('back','Back')}${btn('confirm','Confirm '+icon('arrow'),'','primary')}</div></div>`;
    const options =
      `<label class="fields"><span class="eyebrow">Your answer</span>
        <textarea rows="4" autocomplete="off" placeholder="Write your answer…" spellcheck="false"></textarea></label>
        ${btn('review','Review answer '+icon('arrow'),'','primary',!drafts.get(selected)?.trim())}`;
    return head + `<div class="actions">${options}<div class="note">${icon('shield')}You’ll review before sending.</div>${thread}</div>`;
  }

  function inboxView(id) {
    const rows = inboxRows();
    const index = rows.indexOf(current);
    const title = `${kind === 'All' ? 'Inbox' : kind === 'Asks' ? 'Needs you' : 'Notes'} <span class="count">${rows.length}</span>`;
    const top = `<div class="lineup spread"><h1>${title}</h1>${id === 'mac' ? healthBar() : ''}</div>
      ${id === 'phone' ? healthBar() : ''}
      <div class="cluster filterbar">${segment('layout',['Stack','List'],mode)}
       ${segment('kind',['All','Asks','Notes'],kind)}</div>`;
    if (kind !== 'Notes' && !rows.length) return `<section class="page deck">
      <div class="heading">${top}</div><div class="scroll" data-scroll="waiting">${waitingView()}</div></section>`;
    const body = `<div class="detail" data-scroll="${esc(selected)}-${!!review}">${detailsView(current)}</div>`;
    if (mode === 'Stack') return `<section class="page deck"><div class="heading">${top}</div>
      ${current ? `<div class="browsing lineup spread">
       ${btn('page',icon('back')+' Prev',-1,'',index <= 0)}${hint((index+1)+' of '+rows.length)}
       ${btn('page','Next '+icon('arrow'),1,'',index >= rows.length-1)}</div>` : ''}
      <div class="deckbody ${index < rows.length-1 ? 'hasnext' : ''}"><div class="inspector">${body}</div></div></section>`;
    const list = rows.map(row => {
      const why = problem(row);
      return `<button class="row ${row === current ? 'active' : ''}" data-action="row" data-key="${esc(identity(row))}">
        ${avatar({source:source(row.key.source)})}<span class="row-copy">
          <span class="meta">${row.card ? (row.kind === 'ask' ? 'Decision' : 'Note') : source(row.key.source)} · ${esc(row.card?.from || row.key.object)}</span>
          <span class="row-title">${esc(row.card?.title || row.detail?.ask.title || row.lastMessage || row.askId)}</span>
          ${why ? `<span class="kind warn">${esc(why)}</span>` : ''}</span>${icon('right','chevron')}</button>`;
    }).join('');
    const queue = `<div class="queue"><div class="heading">${top}</div>
      <div class="list" data-scroll="${kind}">${list || detailsView()}</div></div>`;
    if (id === 'phone') return queue + (sheet && current ?
      `<div class="shade"><section class="sheet">${btn('close','Close')}${body}</section></div>` : '');
    return `<div class="workspace">${queue}<section class="inspector">${body}</section></div>`;
  }

  function draw() {
    const status = $('.utils .stat');
    status.classList.toggle('warn',!!offline);
    status.textContent = offline || 'Connected';
    if (!data) return;
    const rows = inboxRows();
    current = rows.find(row => identity(row) === selected) || rows[0];
    selected = current && identity(current);
    if (review && (review.id !== selected || review.offerHash !== current?.detail?.offerHash || problem(current)))
      review = null;
    const alert = offline || warning || (pending ? 'Sending…' : receipt);
    for (const id of Object.keys(devices)) {
      const root = deviceRoot(id), phone = id === 'phone';
      const scroll = new Map([...root.querySelectorAll('[data-scroll]')].map(e => [e.dataset.scroll, e.scrollTop]));
      const active = document.activeElement;
      const editing = root.contains(active) && active.matches('textarea');
      const body = tab === 'agents' ? agentsView(id) : inboxView(id);
      root.innerHTML = `<div class="app">${phone ? androidBar() : navBar(false)}
        ${alert ? `<div role="status" class="notice ${offline || warning ? 'warn' : 'ok'}">${esc(alert)}${pending?.unknown ?
          link('check','Check receipt') : !pending && !offline ? link('dismiss','Dismiss') : ''}</div>` : ''}
        ${body}${phone ? navBar(true) : ''}</div>`;
      for (const el of root.querySelectorAll('[data-scroll]')) el.scrollTop = scroll.get(el.dataset.scroll) || 0;
      const input = root.querySelector('.detail textarea');
      if (input) {
        input.value = drafts.get(selected) || '';
        if (editing) {
          input.focus({preventScroll:true});
          input.setSelectionRange(active.selectionStart, active.selectionEnd);
        }
      }
    }
  }

  async function loadNote() {
    const row = current;
    if (row?.kind !== 'note' || row.card || row.note || row.error || problem(row)) return;
    try {
      const result = await api({op:'detail', key:row.key, revision:row.revision});
      if (result.ok) row.note = result.ok.note;
      else row.error = result.error;
    } catch { row.error = 'Detail unavailable'; }
    if (row === current) draw();
  }

  async function poll() {
    if (polling || (pending && !pending.unknown)) return;
    const request = polling = api({op:'view'});
    try {
      const result = await request;
      if (polling !== request) return;
      if (!result.ok) throw Error(result.error);
      // A deadline can pass without changing the core's stored thread.
      const now = Date.now();
      const agents = new Set(result.ok.agents.map(a => a.id));
      for (const goal of result.ok.goals) {
        goal.expired = Date.parse(goal.until) <= now;
        const members = new Set([goal.chief,...goal.members]);
        for (const entry of goal.messages) {
          const m = entry.message;
          entry.waiting = entry.answered === false && agents.has(m.to.agent) && members.has(m.to.agent) &&
            Date.parse(goal.until) > now && Date.parse(m.expiresAt) > now;
        }
      }
      const snapshot = JSON.stringify(result.ok);
      if (!offline && snapshot === lastView && !current?.error) return;
      lastView = snapshot;
      const first = !data?.work;
      data = result.ok;
      offline = '';
      const cards = (data.work?.cards || []).map(card => ({
        card, key:{source:'infinitary',object:card.id}, kind:card.kind === 'note' ? 'note' : 'ask',
        freshness:data.sources.infinitary
      }));
      const items = [...cards,...data.items];
      asks = items.filter(i => i.kind === 'ask');
      notes = items.filter(i => i.kind === 'note');
      if (data.work) {
        for (const p of data.work.projects)
          p.tasks.sort((a,b) => lanes.indexOf(a.lane)-lanes.indexOf(b.lane));
        data.work.projects.sort((a,b) => Number(!!b.tasks.length)-Number(!!a.tasks.length) ||
          (b.latestAt || '').localeCompare(a.latestAt || ''));
        if (first && data.work.projects.length) expanded.add(data.work.projects[0].key);
      }
      if (!pending && drafts.get(selected) && !asks.some(a => identity(a) === selected))
        warning = 'Question closed. Saved draft · '+drafts.get(selected);
    } catch (e) {
      if (polling !== request) return;
      offline = e.message;
    } finally {
      if (polling === request) polling = null;
    }
    draw();
    loadNote();
  }

  async function submit(check = false) {
    if (check) {
      pending.unknown = false;
    } else {
      if (pending || !review || review.id !== selected || problem(current)) return;
      const { key, revision } = current;
      const { text, offerHash } = review;
      pending = { id:selected, goal: key.source === 'inbox' ? key.object : '',
        request:{ op:'answer', key, revision,
          operationId:crypto.randomUUID(), offerHash, text } };
      review = null;
    }
    polling = null; // Discard any snapshot started before confirmation.
    warning = receipt = '';
    draw();
    const { id, goal, request } = pending;
    const { operationId } = request;
    const lookup = () => api({op:'receipt',operationId}).catch(() => ({error:'unknown'}));
    let result = check ? await lookup() : await api(request).catch(() => ({error:'unknown'}));
    if (!check && result.error === 'unknown') result = await lookup();
    const error = result.error || result.ok?.state;
    if (error === 'unknown') {
      pending.unknown = true;
      warning = 'Outcome unknown · '+operationId+' ';
    } else {
      pending = null;
      if (error) warning = 'Could not send · '+error;
      else {
        drafts.delete(id);
        receipt = 'Receipt · '+deliveryLabel({delivery:result.ok.level});
        if (goal) { tab = 'agents'; goalId = goal; }
      }
    }
    await poll();
    draw();
    if (receipt && goal) for (const el of document.querySelectorAll('.history')) el.scrollTop = el.scrollHeight;
  }

  $('.stage').addEventListener('input', e => {
    if (!e.target.matches('.detail textarea')) return;
    drafts.set(selected,e.target.value);
    for (const input of document.querySelectorAll('.detail textarea')) {
      if (input !== e.target) input.value = e.target.value;
      input.closest('.detail').querySelector('[data-action=review]').disabled = !input.value.trim();
    }
  });

  $('.stage').addEventListener('click', e => {
    const control = e.target.closest('[data-action]');
    if (!control || control.disabled || !data) return;
    const { action, key } = control.dataset;
    if (action === 'confirm') return submit();
    if (action === 'check') return submit(true);
    if (action === 'refresh') return poll();
    if (action === 'jump') {
      const entry = control.closest('.timeline').querySelector(`[data-message="${CSS.escape(key)}"]`);
      entry?.focus();
      return;
    }
    if (action === 'mock' || action === 'go' && !['agents','inbox'].includes(key)) {
      window.open('/mock#'+key, '_blank', 'noopener,noreferrer');
      return;
    }
    review = null;
    switch (action) {
      case 'go': tab = key; goalId = taskKey = ''; kind = 'All'; selected = null; sheet = false; break;
      case 'home': tab = 'agents'; goalId = taskKey = ''; break;
      case 'goal': tab = 'agents'; goalId = key; break;
      case 'project': expanded.has(key) ? expanded.delete(key) : expanded.add(key); break;
      case 'task': taskKey = key; goalId = ''; break;
      case 'expired': showExpired = !showExpired; break;
      case 'ask': case 'card': kind = 'All'; tab = 'inbox'; selected = key; sheet = true; break;
      case 'row': selected = key; sheet = true; break;
      case 'kind': kind = key; sheet = false; break;
      case 'layout': mode = key; sheet = false; break;
      case 'close': sheet = false; break;
      case 'page': {
        const rows = inboxRows();
        selected = identity(rows[rows.indexOf(current)+Number(key)]);
        break;
      }
      case 'review': {
        const text = drafts.get(selected)?.trim();
        if (!presidentAsk(current) || problem(current) || pending) return;
        if (!text || [...text].length > 2048) {
          warning = 'Write between 1 and 2048 characters.';
          break;
        }
        warning = receipt = '';
        review = { id:selected, offerHash:current.detail.offerHash,
          label:text, text };
        break;
      }
      case 'dismiss': warning = receipt = ''; break;
    }
    draw();
    loadNote();
  });
  poll();
  setInterval(() => { if (!document.hidden) poll(); },3000);
  document.addEventListener('visibilitychange', () => { if (!document.hidden) poll(); });
}
