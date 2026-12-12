// Ask a local Hermes gateway to reload MCP servers, as `/reload mcp` does in a chat.
// Usage: node scripts/hermes-reload.mjs PORT SESSION_ID < ticket
// The one-use socket ticket arrives on stdin, never in argv. Prints only the result.
// reload.mcp: tui_gateway/methods_tools.py:353; success is status "reloaded" (server.py:1905).
import { readFileSync } from 'node:fs';

const [port, sid] = process.argv.slice(2);
const ticket = readFileSync(0, 'utf8').trim();
if (!/^[0-9]{1,5}$/.test(port ?? '') || !sid || !/^[\w.-]{1,256}$/.test(ticket)) {
  console.error('Usage: node scripts/hermes-reload.mjs PORT SESSION_ID < ticket');
  process.exit(2);
}
const protocol = 'hermes-gateway-v1';
const ws = new WebSocket(`ws://127.0.0.1:${port}/api/ws`, [protocol, `hermes-gateway-ticket.${ticket}`]);
const timer = setTimeout(() => { console.log('timeout'); process.exit(2); }, 60000);
const done = (code, text) => { clearTimeout(timer); console.log(text); ws.close(); process.exit(code); };
ws.onopen = () => {
  if (ws.protocol !== protocol) done(1, 'unexpected protocol');
  ws.send(JSON.stringify({ jsonrpc: '2.0', id: 1, method: 'reload.mcp', params: { session_id: sid, confirm: true } }));
};
ws.onmessage = (m) => {
  const frame = JSON.parse(m.data);
  if (frame.id !== 1) return;
  const answer = JSON.stringify(frame.result ?? frame.error).slice(0, 800);
  done(frame.result?.status === 'reloaded' ? 0 : 1, answer);
};
ws.onerror = (e) => done(1, `ws error ${e.message ?? ''}`);
