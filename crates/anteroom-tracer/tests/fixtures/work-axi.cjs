#!/usr/bin/env node
// Synthetic, read-only command door. Every invocation is checked by the tests.
const fs = require('node:fs');
const path = require('node:path');
const file = name => path.join(__dirname, name);
const args = process.argv.slice(2);
fs.appendFileSync(file('calls'), JSON.stringify(args)+'\n');
const {projects, tasks, cards, cursor = 'initial', changes = []} = JSON.parse(fs.readFileSync(file('work.json')));
const [, , key] = args;
const task = tasks.find(t => t.key === key);
const count = rows => rows.length+' of '+rows.length;
function reply(value) {
  if (!value) process.exit(1);
  process.stdout.write(JSON.stringify(value));
}
switch (args.join(' ')) {
  case 'project list --json':
    reply({projects, count:count(projects)});
    break;
  case 'task list --limit 1000 --json':
    reply({tasks:tasks.map(({key,title,lane,activity}) => ({key,title,lane,activity})),count:count(tasks)});
    break;
  case 'task show '+key+' --json':
    reply(task && {...task,lines:undefined});
    break;
  case 'task crewmate '+key+' --json':
    reply(task && {key,lines:task.lines});
    break;
  case 'card list --json':
    reply({cards:cards.map(({id}) => ({id})),count:count(cards)});
    break;
  case 'card show '+key+' --full --json':
    reply(cards.find(c => c.id === key));
    break;
  default:
    if (!/^watch( --after [\w-]+)? --for (0|10) --channel inf:cards,inf:cards:thread --json$/.test(args.join(' ')))
      process.exit(2);
    reply({cursor,changes:key === cursor ? [] : changes});
}
