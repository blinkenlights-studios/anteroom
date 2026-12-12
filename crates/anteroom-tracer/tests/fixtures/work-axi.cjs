#!/usr/bin/env node
// Synthetic command door. Every invocation is checked by the tests.
const fs = require('node:fs');
const path = require('node:path');
const file = name => path.join(__dirname, name);
const args = process.argv.slice(2);
fs.appendFileSync(file('calls'), JSON.stringify(args)+'\n');
const {allowance, projects, tasks, cards, cursor = 'initial', changes = []} = JSON.parse(fs.readFileSync(file('work.json')));
const [, , key] = args;
const task = tasks.find(t => t.key === key);
const count = rows => rows.length+' of '+rows.length;
function reply(value) {
  if (!value) process.exit(1);
  process.stdout.write(JSON.stringify(value));
}
switch (args.join(' ')) {
  case 'allowance --json':
    reply({allowance, count:count(allowance)});
    break;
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
    if (args[0] === 'say' && args.at(-1) === '--json') {
      reply(args.includes('--wait') ? {sent:'yes',reply:'The bridge is open. Take the north trail.'}
        : {sent:'yes',to:'your first mate'});
      break;
    }
    if (args[0] === 'card' && args[1] === 'reply' && args.length === 5) {
      reply({card:key,replied:'yes'});
      break;
    }
    if (args[0] === 'card' && args[1] === 'act' && args[4] === '--version' &&
        cards.some(c => c.id === key && c.version === args[5] && c.actions.some(a => a.id === args[3]))) {
      reply({card:key,acted:'yes'});
      break;
    }
    if (!/^watch( --after [\w-]+)? --for (0|10) --channel inf:cards,inf:cards:thread --json$/.test(args.join(' ')))
      process.exit(2);
    reply({cursor,changes:key === cursor ? [] : changes});
}
