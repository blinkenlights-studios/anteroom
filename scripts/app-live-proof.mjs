// Run from app-live-demo.sh --proof only. Chrome talks over private pipes.
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import { createInterface } from 'node:readline';
import { setTimeout as delay } from 'node:timers/promises';

const dir = process.argv[2];
const cli = (...args) => JSON.parse(execFileSync((process.env.CARGO_TARGET_DIR || 'target')+'/debug/anteroom',
  ['--dir',dir,...args], {encoding:'utf8'}));
const bridge = spawn(process.execPath,['scripts/app-live.mjs',dir],{stdio:['ignore','pipe','inherit']});
let chrome;
try {
  const [launch] = await once(createInterface({input:bridge.stdout}),'line');
  const {origin,hash} = new URL(launch);
  const post = (body, authorization, from = origin) => fetch(origin+'/api', {
    method:'POST', headers:{origin:from, authorization, 'content-type':'application/json'}, body:JSON.stringify(body)
  });
  const auth = 'Bearer '+hash.slice(1);
  assert.equal((await post({op:'view'},'')).status,403);
  assert.equal((await post({op:'view'},auth,'null')).status,403);
  assert.equal((await fetch(origin+'/bindings/crew')).status,403);
  const {ok:view} = await (await post({op:'view'},auth)).json();
  assert.doesNotMatch(JSON.stringify(view),/"(binding|route|returnPath|turn|retryAt|task|session)"/);
  const card = view.work.cards.find(row => row.id === 'map');
  const question = view.items.find(row => row.askId === 'urgent-choose');
  assert.equal((await (await post({op:'answer',key:question.key,revision:question.revision,
    offerHash:question.detail.offerHash,text:' \t\n ',operationId:'empty'},auth)).json()).error, 'refused');
  assert.equal(view.work.freshness,'fresh');
  const key = {source:'infinitary',object:card.id};
  for (const op of ['decide','answer','form'])
    assert.equal((await (await post({op,key,choice:'share',operationId:'denied'},auth)).json()).error,'refused');

  chrome = spawn('/usr/bin/google-chrome', ['--headless','--remote-debugging-pipe','--disable-background-networking',
    '--no-first-run','--disable-component-update','--user-data-dir='+dir+'/chrome',
    ...(process.env.CHROME_NO_SANDBOX === '1' ? ['--no-sandbox'] : [])],
    {stdio:['ignore','ignore','ignore','pipe','pipe'],env:{...process.env, HOME:dir}});
  let seq = 0, sessionId, buffer = '';
  const requests = new Map();
  chrome.stdio[4].setEncoding('utf8').on('data', chunk => {
    const parts = (buffer+chunk).split('\0');
    buffer = parts.pop();
    for (const part of parts) {
      const message = JSON.parse(part);
      if (message.method === 'Fetch.requestPaused') forward(message.params);
      requests.get(message.id)?.(message);
      requests.delete(message.id);
      if (message.method === 'Runtime.exceptionThrown')
        console.error(message.params.exceptionDetails.exception.description);
    }
  });
  async function cdp(method,params) {
    const id = ++seq;
    const result = new Promise(resolve => requests.set(id,resolve));
    chrome.stdio[3].write(JSON.stringify({id,sessionId,method,params})+'\0');
    const timeout = setTimeout(() => requests.get(id)?.({error:'Chrome did not respond'}),10000);
    const reply = await result;
    clearTimeout(timeout);
    assert(!reply.error,JSON.stringify(reply.error));
    return reply.result;
  }
  // Some build sandboxes deny sockets to Chrome. Relay only this launch's
  // loopback requests, including the page's actual Origin and token headers.
  async function forward({requestId,request}) {
    assert.equal(new URL(request.url).origin,origin);
    const response = await fetch(request.url,{method:request.method,headers:request.headers,
      body:request.postData,redirect:'error'});
    await cdp('Fetch.fulfillRequest',{requestId,responseCode:response.status,
      responseHeaders:[...response.headers].map(([name,value]) => ({name,value})),
      body:Buffer.from(await response.arrayBuffer()).toString('base64')});
  }
  const {targetId} = await cdp('Target.createTarget',{url:'about:blank'});
  ({sessionId} = await cdp('Target.attachToTarget',{targetId,flatten:true}));
  await cdp('Runtime.enable');
  await cdp('Emulation.setDeviceMetricsOverride',{width:1440,height:950,deviceScaleFactor:1,mobile:false});
  const evaluate = async expression => {
    const r = await cdp('Runtime.evaluate',{expression,returnByValue:true});
    assert(!r.exceptionDetails,r.exceptionDetails?.exception?.description);
    return r.result.value;
  };
  const query = css => `document.querySelector(${JSON.stringify('.mac '+css)})`;
  const click = (action,key) => evaluate(query(`[data-action="${action}"]`+(key ? `[data-key="${key}"]` : ''))+'.click()');
  async function wait(expression) {
    for (let i = 0; i < 100; i++) {
      if (await evaluate(expression)) return;
      await delay(80);
    }
    assert.fail('Timed out waiting for '+expression+'\n'+await evaluate('document.querySelector(".stage")?.innerText'));
  }
  const shots = '.proto/live-shots';
  mkdirSync(shots,{recursive:true});
  async function capture(name) {
    const {data} = await cdp('Page.captureScreenshot',{format:'png'});
    writeFileSync(`${shots}/${name}.png`,Buffer.from(data,'base64'));
  }

  if (process.env.CHROME_LOOPBACK_RELAY === '1')
    await cdp('Fetch.enable',{patterns:[{urlPattern:origin+'/*'}]});
  await cdp('Page.navigate',{url:launch});
  await wait('!!'+query('.chiefname'));
  assert.equal(await evaluate(query('.navcount')+'.textContent'),'2');
  assert.equal(await evaluate(query('.chiefname')+'.textContent'),'First mate');
  assert.equal(await evaluate(query('.brief h3')+'.textContent'),'Clear skies for the morning walk');
  assert.equal(await evaluate(query('.task h2')+'.textContent'),'Map the north trail');
  assert.match(await evaluate(query('.treeitem.active')+'.innerText'),/North trail mapped/);
  assert.match(await evaluate(query('.task')+'.innerText'),/two miles/);
  assert.match(await evaluate(query('.task')+'.innerText'),/Share the route map/);
  assert(!await evaluate('!!'+query('[data-key=winter]')));
  await capture('home');
  await click('expired');
  assert(await evaluate('!!'+query('[data-key=winter]')));
  await click('expired');
  await click('project','CAMP');
  await click('task','CAMP-3');
  assert.match(await evaluate(query('.task')+'.innerText'),/Shelter reserved/);
  await click('project','CAMP');
  await click('task','RIDGE-14');
  await evaluate(query('.task [data-action=card]')+'.click()');
  assert.equal(await evaluate(query('.row.active .row-title')+'.textContent'),'Share the route map?');
  assert.match(await evaluate(query('.cardthread')+'.innerText'),/meeting point/);
  assert.equal(await evaluate('document.querySelectorAll(".mac [data-action=readonly]:disabled").length'),2);
  assert.match(await evaluate(query('.detail')+'.innerText'),/read-only in this tracer/);
  assert.deepEqual(await evaluate('[...document.querySelectorAll(".mac .row .row-title")].map(x=>x.innerText)'),
    ['Share the route map?',question.detail.ask.title,'Clear skies for the morning walk','Base camp is ready']);
  await capture('inbox');
  await click('kind','Notes');
  await wait(query('.detail p')+'?.textContent.includes("Light rain")');
  assert.match(await evaluate(query('.cardthread')+'.innerText'),/rain covers/);
  await capture('note');
  await click('go','agents');
  await click('card');
  assert.match(await evaluate(query('.detail p')+'.innerText'),/Light rain/);
  await click('go','inbox');
  await click('layout','Stack');
  assert.equal(await evaluate(query('.detail h2')+'.textContent'),'Share the route map?');
  await click('page','1');
  await evaluate('document.querySelector("[data-mode=phone]").click()');
  assert(await evaluate('document.querySelector(".phone .detail textarea").clientWidth > 0'));
  await click('go','agents');
  assert(await evaluate('document.querySelector(".phone .treeitem").clientWidth > 0'));
  await capture('phone');
  await evaluate('document.querySelector(".phone [data-key=RIDGE-14]").click()');
  assert.match(await evaluate('document.querySelector(".phone .task").innerText'),/two miles/);
  await evaluate('document.querySelector(".phone [data-action=home]").click()');
  await evaluate('document.querySelector("[data-mode=mac]").click()');
  await click('goal','atlas');
  await wait('!!'+query('[data-message="bridge"]'));
  for (const [entry, label] of [
    [{delivery:'queued'},'waiting to deliver'], [{delivery:'rung'},'notified'],
    [{delivery:'picked up'},'read'], [{delivery:'inbox'},'waiting on you'],
    [{delivery:'queued',pickedUp:true},'read'], [{delivery:'queued',answered:true},'answered'],
    [{delivery:'blocked'},'blocked'], [{delivery:'failed'},'failed']
  ]) assert.equal(await evaluate('deliveryLabel('+JSON.stringify(entry)+')'),label);
  assert.match(await evaluate(query('[data-message="trail"]')+'.innerText'),/answered/);
  assert.match(await evaluate(query('[data-message="choose"]')+'.innerText'),/waiting on you/);
  await click('jump','finding');
  assert.equal(await evaluate('document.activeElement.dataset.message'),'finding');
  await evaluate('document.activeElement.blur()');
  await capture('thread');
  await click('ask');
  const text = 'Take the north trail.\nMeet at the café at 9.';
  const draft = ' \n  '+text+'  \n';
  await evaluate(query('textarea')+'.focus()');
  await cdp('Input.insertText',{text:' \n '});
  assert.equal(await evaluate(query('[data-action=review]')+'.disabled'),true);
  await evaluate(query('textarea')+'.select()');
  await cdp('Input.insertText',{text:draft});
  await click('layout','List');
  assert.equal(await evaluate(query('textarea')+'.value'),draft);
  await capture('list');
  await click('review');
  assert.equal(await evaluate(query('.answer strong')+'.textContent'),text);
  await capture('review');
  await click('confirm');
  await wait('!!'+query('.report p'));
  assert.equal(await evaluate(query('.report p')+'.textContent'),text);
  await capture('answered');
  const thread = cli('agent','--binding',dir+'/bindings/crew','read_thread','{"goalId":"atlas"}');
  assert.equal(thread.messages.find(e => e.message.id === 'choose').presidentAnswer,text);
  assert.equal(thread.messages.find(e => e.message.id === 'trail').answer,'finding');
  await wait(query('[data-message="bridge"]')+'.innerText.includes("read")');
  // Only the fixture changes. The page cannot close a card.
  const file = dir+'/work.json';
  const work = JSON.parse(readFileSync(file));
  work.cards = work.cards.filter(c => c.id !== 'map');
  work.cursor = 'closed';
  work.changes = [{channel:'inf:cards',payload:work.cards.map(c => ({id:c.id}))}];
  writeFileSync(file+'.tmp',JSON.stringify(work));
  renameSync(file+'.tmp',file);
  await click('dismiss');
  await click('go','inbox');
  await click('kind','Asks');
  await wait(query('.count')+'?.textContent === "0"');
  assert.match(await evaluate(query('.app')+'.innerText'),/1 thread in progress/);
  const waiting = await evaluate(query('.waiting')+'.innerText');
  assert.match(waiting,/Waiting on crew/);
  assert.match(waiting,/read/);
  assert.match(waiting,/Check the footbridge/);
  assert.match(waiting,/Which trail should we take/);
  assert.doesNotMatch(waiting,/Waiting on (reviewer|president)/);
  await click('layout','Stack');
  assert.equal(await evaluate(query('.waiting')+'.innerText'),waiting);
  await capture('waiting');
  await click('goal','atlas');
  assert(await evaluate('!!'+query('[data-message="bridge"]')));
  await click('go','inbox');
  await click('kind','Asks');
  cli('agent','--binding',dir+'/bindings/crew','send_message',JSON.stringify({
    goalId:'atlas',id:'checked',kind:'finding',to:{agent:'mate'},replyTo:'bridge',
    urgency:'normal',expiresAt:'2030-01-01T00:00:00Z',body:'The footbridge is open.'
  }));
  await wait(query('.waiting')+' === null');
  assert.equal(await evaluate(query('.count')+'.textContent'),'0');
  await cdp('Page.navigate',{url:origin+'/mock#cockpit'});
  await wait('!!document.querySelector(".mock-page .mac [aria-current=page][data-key=cockpit]")');
  for (const args of readFileSync(dir+'/calls','utf8').trim().split('\n').map(JSON.parse))
    assert.match(args.join(' '),/^(watch |project list |card (list|show) |task (list|show|crewmate) )/);
  console.log('Chrome passed. Verified projects, task reports, read-only cards, delivery labels and reviewed local answers.');
} finally {
  if (chrome && chrome.exitCode === null && chrome.signalCode === null) {
    chrome.kill();
    await once(chrome,'exit');
  }
  bridge.kill();
}
