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
  let tab = 'agents', goalId = '', mode = 'Stack', kind = 'ask', selected, sheet = false;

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

  function waitingView() {
    const threads = [];
    for (const goal of data.goals) {
      const waiting = goal.messages.filter(e => e.waiting);
      if (!waiting.length) continue;
      const last = goal.messages.at(-1);
      const message = e => `<div class="stack dense">
        <div class="cluster spread">
          <strong>${e.waiting ? 'Waiting on '+esc(e.message.to.agent) : 'Last message from '+esc(e.message.from)}</strong>
          <div class="cluster">${badge(esc(e.delivery),trouble(e) ? 'urgent' : 'soft')}${e.pickedUp ? badge('picked up','ok') : ''}</div>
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

  function treeView() {
    const branches = data.goals.map(g => {
      const waiting = asks.some(a => presidentAsk(a) && a.key.object === g.goalId);
      return `<div class="branch">
        <button class="projectrow" data-action="goal" data-key="${esc(g.goalId)}">
          ${icon('shield')}<b>${esc(g.goalId)}</b><span class="grow">${g.messages.length} messages</span>
          ${waiting ? badge('Needs you','warn') : ''}${icon('right')}</button>
        <div class="bough"><div class="treeitem"><button class="grow" data-action="goal" data-key="${esc(g.goalId)}">
          <strong>${esc(g.chief)} · Chief</strong><small>${esc(g.members.join(' · '))}</small>
          ${g.messages.filter(trouble).map(e => badge(esc(e.message.id)+' · '+esc(e.delivery),'urgent')).join('')}
        </button></div></div></div>`;
    }).join('');
    return `<div class="treebar lineup spread"><span class="sub">Goals</span>${hint(data.goals.length)}</div>
      <div class="tree">${branches || hint('No configured goals.')}</div>
      ${sub('Roster') + data.agents.map(a => `<div class="lineup">
        <span class="monogram">${icon(source(a.source))}</span><strong class="grow">${esc(a.id)}</strong>
        ${hint(source(a.source))}</div>`).join('')}`;
  }

  function overview() {
    return `<div class="brief stack dense">
       <span class="sub cyan">${icon('star')} Latest summary</span>
       <p>${asks.length} ${asks.length === 1 ? 'ask needs' : 'asks need'} you · ${notes.length} ${notes.length === 1 ? 'note' : 'notes'}</p>
       ${notes.slice(0,2).map(n => `<div class="fyi"><b>FYI</b>${link('note',esc(n.lastMessage),identity(n))}</div>`).join('')}
       <div class="cluster">${link('go','Open Inbox '+icon('arrow'),'inbox')}${link('notes','All notes')}</div></div>
       ${asks.filter(presidentAsk).map(a => pick('ask',identity(a),'Anteroom',
         a.detail?.ask.detail || a.askId,a.detail?.ask.title || a.freshness,false,badge('Inbox','warn'))).join('')}
       ${data.goals.map(g => {
         const latest = g.messages.at(-1);
         const m = latest?.message;
         return `<div class="box stack dense">
           <div class="lineup spread"><b>${esc(g.goalId)}</b>${link('goal','Goal thread '+icon('arrow'),g.goalId)}</div>
           ${m ? hint(esc(m.from)+' · '+esc(m.kind))+'<p>'+esc(m.body)+'</p>' : hint('No messages yet.')}
           ${latest?.presidentAnswer ? hint('President’s answer')+'<p>'+esc(latest.presidentAnswer)+'</p>' : ''}
           ${g.messages.filter(trouble).map(e => `<span class="urgent">${icon('alert')} ${esc(e.message.id)} · ${esc(e.delivery)}</span>`).join('')}
         </div>`;
       }).join('')}`;
  }

  function timelineView(g) {
    const messages = g.messages.map(e => {
      const m = e.message;
      const ask = asks.find(a => a.askId === e.askId && presidentAsk(a));
      return `<article data-message="${esc(m.id)}" tabindex="-1">
        <div class="lineup spread"><strong>${esc(m.from)} ${icon('arrow')} ${esc(m.to.agent || m.to.goal)}</strong>
          <div class="cluster">${badge(esc(e.delivery),trouble(e) ? 'urgent' : 'soft')}${e.pickedUp ? badge('picked up','ok') : ''}</div></div>
        <div class="cluster"><span class="sub ${m.urgency === 'urgent' ? 'warn' : 'cyan'}">${esc(m.kind)}</span>
        ${hint('#'+esc(m.id))}
        ${m.replyTo ? link('jump','Reply to '+esc(m.replyTo),m.replyTo) : ''}
        ${e.answer ? link('jump','Answer · '+esc(e.answer),e.answer) : ''}</div>
        <p>${esc(m.body)}</p>${e.routeError ? banner(esc(e.routeError)) : ''}
        ${e.presidentAnswer !== undefined ? `<div class="report"><span class="sub ok">President’s answer</span><p>${esc(e.presidentAnswer)}</p></div>` :
          ask ? link('ask','Answer in Inbox '+icon('arrow'),identity(ask)) : ''}
      </article>`;
    }).join('');
    return `<div class="stack goalpage">
      <div class="lineup spread">${link('home',icon('back')+' Summary')}
        ${btn('mock',icon('pause')+' Pause delegation '+mock,'','',true)}</div>
      <div class="cluster">${badge('Chief · '+esc(g.chief),'cyan')}${hint('Members · '+esc([...new Set([g.chief,...g.members])].join(' · ')))}</div>
      <div class="timeline">${messages || hint('No messages yet.')}</div></div>`;
  }

  function agentsView(id) {
    const chief = data.agents.find(a => a.id === data.chief);
    const goal = data.goals.find(g => g.goalId === goalId);
    const tree = treeView();
    const side = `<div class="side trunk">${heading('mac','Agents')}<div class="scroll stack" data-scroll="tree">${tree}</div></div>`;
    const header = goal ? `<div class="sub cyan">${icon('shield')} Private goal thread</div><h2>${esc(goal.goalId)}</h2>` :
      `<span class="orbit">${icon(source(chief?.source))}</span><div class="grow"><div class="sub cyan">Chief of staff</div>
         <div class="chiefname">${esc(data.chief || 'No roster')}</div></div>${btn('mock',icon('wave')+' Live call '+mock,'','callbtn',true)}`;
    return split(id,true,side,`<section class="thread chiefpane pane">
      <div class="chiefhead lineup">${header}</div>
      <div class="scope cluster spread">${goal ? 'Until '+deadline(goal.until) : chief ? source(chief.source)+' · All projects' : 'Start the core with --agents for goal threads.'}${healthBar()}</div>
      <div class="scroll history" data-scroll="goal-${esc(goalId)}">${goal ? timelineView(goal) : overview() + (id === 'phone' ? tree : '')}</div>
      ${goal || !chief ? '' : `<div class="composer stack dense">
        <textarea rows="2" disabled placeholder="Message ${esc(data.chief)}…  (mock)"></textarea>
        <div class="lineup">${btn('mock',icon('clip')+' '+mock,'','',true)}${btn('mock',icon('mic')+' Hold to talk '+mock,'','',true)}
        ${btn('mock','Send '+mock,'','primary',true)}</div></div>`}
    </section>`);
  }

  function problem(row) {
    if (offline) return 'Core unavailable';
    if (row.error || row.freshness !== 'fresh' || data.sources[row.key.source] !== 'fresh')
      return row.error || 'Stale source or expired offer';
    if (row.kind === 'note') return '';
    const d = row.detail;
    if (!d) return 'Detail unavailable';
    if (d.claimed) return 'Already claimed';
    if (Date.parse(d.ask.expiresAt) <= Date.now()) return 'Expired';
    if (row.key.source !== 'inbox' && (d.render?.openInSource || d.render?.questions?.length || !d.render?.actions?.length))
      return 'Open in source';
    return '';
  }

  function detailsView(row) {
    if (!row) return center('passed',kind === 'ask' ? 'No asks' : 'No notes','Check source freshness above.');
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
    const options = key.source === 'inbox' ?
      `<label class="fields"><span class="eyebrow">Your answer</span>
        <textarea rows="4" autocomplete="off" placeholder="Write your answer…" spellcheck="false"></textarea></label>
        ${btn('review','Review answer '+icon('arrow'),'','primary',!drafts.get(selected)?.trim())}` :
      detail.render.actions.map(a => btn('choose',esc(a.label) + (detail.render.recommended === a.id ?
        badge('Recommended') : ''),a.id)).join('');
    return head + `<div class="actions">${options}<div class="note">${icon('shield')}You’ll review before sending.</div>${thread}</div>`;
  }

  function inboxView(id) {
    const rows = kind === 'ask' ? asks : notes;
    const index = rows.indexOf(current);
    const title = `${kind === 'ask' ? 'Needs you' : 'Notes'} <span class="count">${rows.length}</span>`;
    const top = `<div class="lineup spread"><h1>${title}</h1>${id === 'mac' ? healthBar() : ''}</div>
      ${id === 'phone' ? healthBar() : ''}
      <div class="cluster filterbar">${segment('layout',['Stack','List'],mode)}
       ${segment('kind',['Asks','Notes'],kind === 'ask' ? 'Asks' : 'Notes')}</div>`;
    if (kind === 'ask' && !rows.length) return `<section class="page deck">
      <div class="heading">${top}</div><div class="scroll" data-scroll="waiting">${waitingView()}</div></section>`;
    const body = `<div class="detail" data-scroll="${esc(selected)}-${!!review}">${detailsView(current)}</div>`;
    if (mode === 'Stack') return `<section class="page deck"><div class="heading">${top}</div>
      ${current ? `<div class="browsing lineup spread">
       ${btn('page',icon('back')+' Prev',-1,'',index <= 0)}${hint((index+1)+' of '+rows.length)}
       ${btn('page','Next '+icon('arrow'),1,'',index >= rows.length-1)}</div>` : ''}
      <div class="deckbody ${index < rows.length-1 ? 'hasnext' : ''}"><div class="inspector">${body}</div></div></section>`;
    const list = rows.map(row => {
      const why = problem(row);
      return `<button class="row ${row === current ? 'active' : ''}" data-action="${kind}" data-key="${esc(identity(row))}">
        ${avatar({source:source(row.key.source)})}<span class="row-copy">
          <span class="meta">${source(row.key.source)} · ${esc(row.key.object)}</span>
          <span class="row-title">${esc(row.detail?.ask.title || row.lastMessage || row.askId)}</span>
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
    const rows = kind === 'ask' ? asks : notes;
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
    if (row?.kind !== 'note' || row.note || row.error || problem(row)) return;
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
      data = result.ok;
      offline = '';
      asks = data.items.filter(i => i.kind === 'ask').sort((a,b) => presidentAsk(b) - presidentAsk(a));
      notes = data.items.filter(i => i.kind === 'note');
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
      const { key, revision, detail } = current;
      const { text, choice, offerHash } = review;
      pending = { id:selected, goal: key.source === 'inbox' ? key.object : '',
        request:{ op:choice === undefined ? 'answer' : 'decide', key, revision,
          operationId:crypto.randomUUID(), offerHash, text, choice } };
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
        receipt = 'Receipt · '+result.ok.level;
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
      case 'go': tab = key; goalId = ''; kind = 'ask'; sheet = false; break;
      case 'home': case 'goal': tab = 'agents'; goalId = key; break;
      case 'notes': tab = 'inbox'; kind = 'note'; sheet = false; break;
      case 'ask': case 'note': tab = 'inbox'; kind = action; selected = key; sheet = true; break;
      case 'kind': kind = key === 'Asks' ? 'ask' : 'note'; sheet = false; break;
      case 'layout': mode = key; sheet = false; break;
      case 'close': sheet = false; break;
      case 'page': {
        const rows = kind === 'ask' ? asks : notes;
        selected = identity(rows[rows.indexOf(current)+Number(key)]);
        break;
      }
      case 'choose': case 'review': {
        const text = drafts.get(selected)?.trim();
        if (problem(current) || pending) return;
        const choice = current.detail.render?.actions.find(a => a.id === key);
        if (!choice && (!text || [...text].length > 2048)) {
          warning = 'Write between 1 and 2048 characters.';
          break;
        }
        warning = receipt = '';
        review = { id:selected, offerHash:current.detail.offerHash,
          label:choice ? choice.label+' · '+choice.id : text, choice:choice?.id, text };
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
