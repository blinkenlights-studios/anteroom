// One loopback screen. Only the owner knows agent bindings and host routes.
import { createServer } from 'node:http';
import { connect } from 'node:net';
import { createHash, randomBytes } from 'node:crypto';
import { lstatSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const dir = process.argv[2];
if (!dir || process.argv.length !== 3) throw Error('Usage: node scripts/app-live.mjs OWNER_DIR');
const stat = lstatSync(dir);
if (!stat.isDirectory() || stat.uid !== process.getuid() || stat.mode & 0o077)
  throw Error('Private owner directory required');

// One request per stream. A response can span any number of reads.
async function frame(channel, message) {
  const data = Buffer.from(JSON.stringify(message));
  const size = Buffer.alloc(4);
  size.writeUInt32BE(data.length);
  const socket = connect(join(dir, channel + '.sock'));
  socket.setTimeout(45000, () => socket.destroy(Error('Timeout')));
  try {
    socket.write(Buffer.concat([size, data]));
    let bytes = Buffer.alloc(0);
    for await (const part of socket) {
      bytes = Buffer.concat([bytes, part]);
      if (bytes.length < 4) continue;
      const n = bytes.readUInt32BE();
      if (n < 1 || n > 1048576) break;
      if (bytes.length >= n + 4) return JSON.parse(bytes.toString('utf8', 4, n + 4));
    }
    throw Error('Missing screen response');
  } finally {
    socket.destroy();
  }
}
const read = (op, fields) => frame('read', { op, ...fields });
const owner = await read('ready');
if (!owner.ok?.pid || owner.ok.pid !== (await frame('decision', { op: 'ready' })).ok?.pid)
  throw Error('Owner not ready');

async function view() {
  const sources = await read('sources');
  if (sources.error) return sources;
  const snapshot = await read('snapshot');
  if (snapshot.error) return snapshot;
  const items = snapshot.ok.items.filter(i => ['ask', 'note'].includes(i.kind));
  for (const item of items) {
    // Snapshot already includes note titles. Read note bodies only when opened.
    if (item.kind === 'ask' && item.freshness === 'fresh') {
      const { key, revision } = item;
      const result = await read('detail', { key, revision });
      if (result.ok?.ask?.id === item.askId) item.detail = result.ok;
      else item.error = result.error || 'superseded';
    }
  }
  const roster = sources.ok.inbox ? await read('roster') : { ok: { agents: [], goals: [] } };
  if (roster.error) return roster;
  for (const goal of roster.ok.goals) {
    const thread = await read('thread', { goalId: goal.goalId });
    if (thread.error) return thread;
    Object.assign(goal, thread.ok);
  }
  return { ok: { sources: sources.ok, items, ...roster.ok } };
}

async function screen({ op, key, revision, offerHash, operationId, text, choice }) {
  if (op === 'view') return view();
  if (op === 'receipt') return read('receipt', { id: operationId });
  if (!['detail', 'answer', 'decide'].includes(op)) return { error: 'refused' };
  const result = await read('detail', { key, revision });
  if (result.error || op === 'detail') return result;
  const { ask, render, claimed } = result.ok;
  if (!ask || claimed || !offerHash || result.ok.offerHash !== offerHash)
    return { error: 'superseded' };
  const body = { version: 1, operationId };
  if (op === 'answer') {
    if (ask.source !== 'inbox' || typeof text !== 'string' || !text.trim() || [...text].length > 2048)
      return { error: 'refused' };
    const draft = { version: 1, recipient: ask.source, session: ask.sessionId, revision,
      expiresAt: ask.expiresAt, askId: ask.id, occurrence: key.occurrence, question: ask.title, text };
    const hash = createHash('sha256').update(JSON.stringify(draft, Object.keys(draft).sort())).digest('hex');
    body.draft = { ...draft, hash, reviewed: true };
  } else {
    if (!render || render.openInSource || render.questions?.length ||
        !render.actions.some(a => a.id === choice)) return { error: 'refused' };
    body.channel = 'decision';
    body.caller = { kind: 'screen', deviceId: 'local-screen' };
    body.target = { key, revision, askId: ask.id, expiresAt: ask.expiresAt };
    body.decision = { scope: 'one-shot', choice };
  }
  return frame('decision', { op: op === 'answer' ? 'reply' : 'decide', body: JSON.stringify(body) });
}

const asset = name => readFileSync(new URL('../.proto/mockup/' + name, import.meta.url), 'utf8');
const template = asset('index.html');
const script = asset('live.js');
const style = asset('live.css');
const token = randomBytes(32).toString('hex');
const server = createServer(async (req, res) => {
  const host = '127.0.0.1:' + server.address().port;
  const h = req.headers;
  res.setHeader('Cache-Control', 'no-store');
  res.setHeader('Referrer-Policy', 'no-referrer');
  res.setHeader('X-Content-Type-Options', 'nosniff');
  res.setHeader('Content-Security-Policy', "frame-ancestors 'none'");
  if (h.host !== host) return res.writeHead(403).end();
  if (req.method === 'GET' && ['/', '/mock'].includes(req.url)) {
    const mock = req.url === '/mock';
    const nonce = randomBytes(18).toString('base64');
    const page = template
      .replace("script-src 'unsafe-inline'", `script-src 'nonce-${nonce}'${mock ? '' : "; connect-src 'self'"}`)
      .replace('<script>', `<script nonce="${nonce}">`)
      .replace('</style>', () => style + '</style>')
      .replace('/* LIVE_SCREEN */', () => mock ? "document.body.classList.add('mock-page');" : script);
    return res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' }).end(page);
  }
  if (req.method !== 'POST' || req.url !== '/api' || h.origin !== 'http://' + host ||
      h.authorization !== 'Bearer ' + token || h['content-type'] !== 'application/json')
    return res.writeHead(403).end();
  try {
    const chunks = [];
    let length = 0;
    for await (const part of req) {
      length += part.length;
      if (length > 65536) return res.writeHead(413).end();
      chunks.push(part);
    }
    const response = await screen(JSON.parse(Buffer.concat(chunks)));
    res.writeHead(200, { 'Content-Type': 'application/json' }).end(JSON.stringify(response));
  } catch {
    res.writeHead(502).end();
  }
});
server.listen(0, '127.0.0.1', () => console.log(`http://127.0.0.1:${server.address().port}/#${token}`));
