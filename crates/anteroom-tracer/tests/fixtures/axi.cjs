#!/usr/bin/env node
// Private capture mode records verbs only. The public write test uses invented fields.
const fs = require('node:fs');
const path = require('node:path');
const here = name => path.join(__dirname, name);
const captured = fs.existsSync(here('capture'));
const args = process.argv.slice(2);
const [card, op, id] = args;
fs.appendFileSync(here('calls'), JSON.stringify(captured ? args.slice(0, 2) : args) + '\n');
if (card !== 'card') process.exit(1);
if (op === 'list' && args.join(' ') === 'card list --json') {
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
