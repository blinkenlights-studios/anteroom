#!/usr/bin/env node
// Private capture mode records verbs only. The public write test uses invented fields.
const fs = require('node:fs');
const path = require('node:path');
const here = name => path.join(__dirname, name);
const captured = fs.existsSync(here('capture'));
const args = process.argv.slice(2);
const [card, op, id] = args;
fs.appendFileSync(here('calls'), JSON.stringify(captured ? args.slice(0, 2) : args) + '\n');
if (!captured && card === 'say' && args.length === 3 && id === '--json') {
  process.stdout.write(JSON.stringify({sent:'yes',to:'your first mate'}));
} else if (!captured && card === 'task' && op === 'show' && args[3] === '--json') {
  process.stdout.write(fs.readFileSync(here('task')));
} else if (!captured && card === 'task' && op === 'steer' && args.length === 5 && args[4] === '--json') {
  if (fs.existsSync(here('fail'))) process.exit(2);
  process.stdout.write(JSON.stringify({task:id,steered:'yes'}));
} else if (card === 'watch') {
  if (fs.existsSync(here('watch-fail'))) process.exit(2);
  const after = op === '--after' ? id : '';
  // Like the door: --channel keeps only those pushes, whole, while the cursor moves past the rest.
  const at = args.indexOf('--channel');
  const wanted = at >= 0 ? args[at + 1].split(',') : null;
  const keep = change => !wanted || wanted.includes(change.channel);
  if (fs.existsSync(here('watch-capture'))) {
    const file = after ? 'watch-after.json' : 'watch-first.json';
    process.stdout.write(fs.readFileSync(here('watch-capture/' + file)));
  } else if (fs.existsSync(here('wake'))) {
    const batch = JSON.parse(fs.readFileSync(here('wake'), 'utf8'));
    if (batch.cursor === after) {
      batch.changes = [];
      batch.reloaded = false;
    } else batch.changes = batch.changes.filter(keep);
    process.stdout.write(JSON.stringify(batch));
  } else {
    const cursor = fs.existsSync(here('cursor')) ? fs.readFileSync(here('cursor'), 'utf8') : 'initial';
    const changes = (cursor === after ? [] : [{cursor,channel:'inf:event',at:'2026-01-01T00:00:00Z',summary:'ignored'}]).filter(keep);
    process.stdout.write(JSON.stringify({cursor,changes,...(after && after !== cursor ? {reloaded:true} : {})}));
  }
} else if (args.join(' ') === 'project list --json') {
  process.stdout.write('{"count":"1 of 1","projects":[{"key":"T","name":"Trails"}]}');
} else if (args.join(' ') === 'task crewmate T-1 --json') {
  process.stdout.write('{"key":"T-1","lines":[]}');
} else if (card === 'task' && op === 'list') {
  process.stdout.write(fs.existsSync(here('tasks')) ? fs.readFileSync(here('tasks')) : '{"tasks":[],"count":"0 tasks"}');
} else if (card !== 'card') process.exit(1);
else if (op === 'list' && args.join(' ') === 'card list --json') {
  process.stdout.write(fs.readFileSync(here(captured ? 'capture/card-list.json' : 'list')));
} else if (op === 'show' && args.slice(3).join(' ') === '--full --json' && /^[\w-]+$/.test(id)) {
  if (captured) {
    const file = fs.readdirSync(here('capture')).find(n => n.startsWith('card-show-') &&
      n.endsWith('.json') && JSON.parse(fs.readFileSync(here('capture/' + n))).id === id);
    if (!file) process.exit(1);
    process.stdout.write(fs.readFileSync(here('capture/' + file)));
  } else {
    process.stdout.write(fs.readFileSync(here(id + '.json')));
  }
} else if (!captured && op === 'act' && args[4] === '--version') {
  if (fs.existsSync(here('fail'))) process.exit(2);
  process.stdout.write('command complete\n');
} else process.exit(1);
