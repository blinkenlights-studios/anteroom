const assert = require('node:assert/strict');
const fc = require('fast-check');
const { check, flows, read } = require('./check-flows.cjs');

// Flow brief: every step is schema-checked and cross-step bindings are preserved.
for (const [name, types] of Object.entries(flows)) {
  for (let index = 0; index < types.length; index += 1) {
    const flow = read(name);
    flow[index].message.version = 2;
    assert.throws(() => check(flow, types), undefined, `${name} step ${index + 1} must reject an invalid version`);
  }
}

fc.assert(fc.property(fc.oneof(fc.constant('ask-1'), fc.stringMatching(/^ask-[a-z0-9]{1,12}$/)), (id) => {
  const flow = read('intake');
  flow[2].message.askId = id;
  if (id === flow[1].message.id) check(flow, flows.intake);
  else assert.throws(() => check(flow, flows.intake));
}), { seed: 20261211, numRuns: 1000 });

fc.assert(fc.property(fc.integer({ min: 0, max: 10000 }), fc.integer({ min: 0, max: 10000 }), (before, after) => {
  const flow = read('snapshots');
  flow[0].message.cursor['core-1'] = before;
  flow[1].message.cursor['core-1'] = after;
  if (after > before) check(flow, flows.snapshots);
  else assert.throws(() => check(flow, flows.snapshots));
}), { seed: 20261212, numRuns: 1000 });

fc.assert(fc.property(fc.oneof(fc.constant('operation-1'), fc.stringMatching(/^operation-[a-z0-9]{1,12}$/)), (id) => {
  const flow = read('delivery');
  flow[2].message.payload.operationId = id;
  if (id === flow[1].message.id) check(flow, flows.delivery);
  else assert.throws(() => check(flow, flows.delivery));
}), { seed: 20261213, numRuns: 1000 });
fc.assert(fc.property(fc.oneof(fc.constantFrom('blue', 'green'), fc.stringMatching(/^[a-z0-9]{1,12}$/)), (choice) => {
  const flow = read('intake');
  flow[3].message.choice = choice;
  flow[4].message.payload.choice = choice;
  flow[4].message.sourceContext.answers.choice = choice;
  if (choice === 'green') {
    flow[3].message.text = 'Green';
    flow[3].message.hash = 'hash-green';
    flow[4].message.draftHash = 'hash-green';
  }
  if (choice === 'blue' || choice === 'green') check(flow, flows.intake);
  else assert.throws(() => check(flow, flows.intake));
}), { seed: 20261214, numRuns: 1000 });
const mismatchedAskOwner = read('intake');
mismatchedAskOwner[1].message.owner = 'core-2';
assert.throws(() => check(mismatchedAskOwner, flows.intake), /intake owner/, 'ask owner mismatch must be rejected');

fc.assert(fc.property(fc.oneof(fc.constant('core-1'), fc.stringMatching(/^core-[a-z0-9]{1,12}$/)), (owner) => {
  const flow = read('intake');
  flow[5].message.owner = owner;
  if (owner === flow[0].message.owner) check(flow, flows.intake);
  else assert.throws(() => check(flow, flows.intake), /receipt owner/);
}), { seed: 20261219, numRuns: 1000 });

fc.assert(fc.property(fc.integer({ min: 0, max: 10000 }), fc.integer({ min: 0, max: 10000 }), (before, after) => {
  const flow = read('intake');
  flow[0].message.ownerSequence = before;
  flow[5].message.ownerSequence = after;
  if (after > before) check(flow, flows.intake);
  else assert.throws(() => check(flow, flows.intake), /owner sequence must advance/);
}), { seed: 20261220, numRuns: 1000 });

for (const [index, field] of [[3, 'choice'], [4, 'payload'], [4, 'answers']]) {
  const flow = read('intake');
  if (field === 'choice') flow[index].message.choice = 'green';
  else if (field === 'payload') flow[index].message.payload.choice = 'green';
  else flow[index].message.sourceContext.answers.choice = 'green';
  assert.throws(() => check(flow, flows.intake), /reviewed choice binding/);
  const missing = read('intake');
  if (field === 'choice') delete missing[index].message.choice;
  else if (field === 'payload') {
    missing[index].message.payload.note = 'Additional context';
    delete missing[index].message.payload.choice;
  } else delete missing[index].message.sourceContext.answers.choice;
  assert.throws(() => check(missing, flows.intake), /reviewed choice binding/);
}

for (const [field, value] of Object.entries({ hash: 'other-hash', session: 'other-session', recipient: 'other-source', text: 'Different text' })) {
  const flow = read('delivery');
  flow[0].message[field] = value;
  assert.throws(() => check(flow, flows.delivery), undefined, `follow-up must bind draft ${field}`);
}

const duplicate = read('intake');
for (const options of [duplicate[0].message.payload.options, duplicate[1].message.options, duplicate[4].message.sourceContext.options]) {
  options.push(structuredClone(options[0]));
}
assert.throws(() => check(duplicate, flows.intake), /semantic contract failure/);
for (const index of [0, 1, 4]) {
  const flow = read('intake');
  const message = flow[index].message;
  const options = index === 0 ? message.payload.options : index === 1 ? message.options : message.sourceContext.options;
  options.push(structuredClone(options[0]));
  assert.throws(() => check(flow, flows.intake), /semantic contract failure/);
}

fc.assert(fc.property(fc.oneof(fc.constant('core-1'), fc.stringMatching(/^core-[a-z0-9]{1,12}$/)), (owner) => {
  const flow = read('sync');
  flow[1].message.owner = owner;
  flow[1].message.events[0].owner = owner;
  if (owner === flow[0].message.owner) check(flow, flows.sync);
  else assert.throws(() => check(flow, flows.sync), /sync owner must stay fixed/);
}), { seed: 20261221, numRuns: 1000 });

// Issue 73: legal sync messages may revise a row or carry an empty keep-alive.
const revisedSync = read('sync');
revisedSync[1].message.events[0].revision += 1;
revisedSync[1].message.items[0].revision += 1;
check(revisedSync, flows.sync);
const keepAlive = read('sync');
keepAlive[1].message.events = [];
keepAlive[1].message.items = [];
keepAlive[1].message.cursor = keepAlive[0].message.cursor;
check(keepAlive, flows.sync);
keepAlive[1].message.cursor = 999;
assert.throws(() => check(keepAlive, flows.sync), /semantic contract failure/);

fc.assert(fc.property(fc.integer({ min: 0, max: 10000 }), fc.integer({ min: 0, max: 10000 }), (before, after) => {
  const flow = read('sync');
  flow[0].message.cursor = before;
  flow[0].message.events[0].ownerSequence = before;
  flow[1].message.cursor = after;
  flow[1].message.events[0].ownerSequence = after;
  check(flow, flows.sync);
}), { seed: 20261222, numRuns: 1000 });
// Issue 73: each sync message must enforce its carried event and row contracts.
for (const index of [0, 1]) for (const field of ['source', 'account', 'object', 'occurrence', 'revision', 'empty', 'options']) {
  const flow = read('sync');
  const message = flow[index].message;
  const row = structuredClone(message.items[0]);
  if (field === 'empty') message.events = [];
  else if (field === 'options') {
    const event = read('sync')[0].message.events[0];
    event.ownerSequence = message.cursor;
    event.payload.options.push(structuredClone(event.payload.options[0]));
    message.events[0] = event;
  } else if (field === 'revision') row.revision = 999;
  else row.key[field] = `unrelated-${field}`;
  if (!['empty', 'options'].includes(field)) message.items.push(row);
  assert.throws(() => check(flow, flows.sync), /semantic contract failure/, `step ${index}: ${field} must fail`);
}
console.log('Flow identity, choice, owner, sequence and cursor properties passed 1000 cases each.');
