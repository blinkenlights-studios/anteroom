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

fc.assert(fc.property(fc.oneof(fc.constant('ask-1'), fc.stringMatching(/^ask-[a-z0-9]{1,12}$/)), (askId) => {
  const flow = read('decision');
  flow[1].message.target.askId = askId;
  if (askId === flow[0].message.id) check(flow, flows.decision);
  else assert.throws(() => check(flow, flows.decision), /decision target ask ID/);
}), { seed: 20261223, numRuns: 1000 });

// Decision flow review: both target occurrences must identify the original ask.
fc.assert(fc.property(fc.oneof(fc.constant('ask-1'), fc.stringMatching(/^ask-[a-z0-9]{1,12}$/)), (occurrence) => {
  const flow = read('decision');
  flow[1].message.target.key.occurrence = occurrence;
  flow[2].message.target.occurrence = occurrence;
  if (occurrence === flow[0].message.id) check(flow, flows.decision);
  else assert.throws(() => check(flow, flows.decision), /decision target occurrence/);
}), { seed: 20261229, numRuns: 1000 });

fc.assert(fc.property(fc.integer({ min: 0, max: 10000 }), fc.integer({ min: 0, max: 10000 }), (askRev, envelopeRev) => {
  const flow = read('decision');
  flow[0].message.revision = askRev;
  flow[1].message.target.revision = envelopeRev;
  flow[2].message.sourceContext.reviewRevision = envelopeRev;
  if (askRev === envelopeRev) check(flow, flows.decision);
  else assert.throws(() => check(flow, flows.decision), /decision target revision/);
}), { seed: 20261224, numRuns: 1000 });

fc.assert(fc.property(fc.oneof(fc.constant('operation-1'), fc.stringMatching(/^operation-[a-z0-9]{1,12}$/)), (id) => {
  const flow = read('decision');
  flow[1].message.operationId = id;
  if (id === flow[2].message.id) check(flow, flows.decision);
  else assert.throws(() => check(flow, flows.decision), /decision operation ID/);
}), { seed: 20261225, numRuns: 1000 });

fc.assert(fc.property(fc.oneof(fc.constantFrom('blue', 'green'), fc.stringMatching(/^[a-z0-9]{1,12}$/)), (choice) => {
  const flow = read('decision');
  flow[1].message.decision.choice = choice;
  flow[2].message.payload.choice = choice;
  flow[2].message.sourceContext.answers.choice = choice;
  if (choice === 'blue' || choice === 'green') check(flow, flows.decision);
  else assert.throws(() => check(flow, flows.decision));
}), { seed: 20261226, numRuns: 1000 });

// Decision flow review: only card actions and the original open offer are valid.
for (const action of ['reply', 'card act', 'task message', 'steer', 'approval decision', 'follow-up']) {
  const flow = read('decision');
  flow[2].message.action = action;
  if (action === 'reply') Object.assign(flow[2].message.target, { session: 'session-1', returnPath: 'request-1' });
  if (action === 'card act') check(flow, flows.decision);
  else assert.throws(() => check(flow, flows.decision), action === 'follow-up' ? /operation:/ : /decision operation action/);
}
fc.assert(fc.property(fc.oneof(fc.constant('open'), fc.stringMatching(/^[a-z]{1,20}$/)), (lifecycle) => {
  const flow = read('decision');
  flow[2].message.sourceContext.lifecycle = lifecycle;
  if (lifecycle === 'open') check(flow, flows.decision);
  else assert.throws(() => check(flow, flows.decision), /decision operation lifecycle/);
}), { seed: 20261228, numRuns: 1000 });
fc.assert(fc.property(fc.stringMatching(/^[a-zA-Z0-9 ]{1,30}$/), (label) => {
  const flow = read('decision');
  flow[2].message.sourceContext.options[0].label = label;
  if (label === 'Blue') check(flow, flows.decision);
  else assert.throws(() => check(flow, flows.decision), /decision operation options/);
}), { seed: 20261227, numRuns: 1000 });
for (const [mutate, reason] of [
  [(flow) => { flow[2].message.action = 'steer'; }, /decision operation action/],
  [(flow) => { flow[2].message.sourceContext.lifecycle = 'closed'; }, /decision operation lifecycle/],
  [(flow) => { flow[2].message.sourceContext.options[0].label = 'Different action'; }, /decision operation options/],
  [(flow) => { flow[1].message.decision.choice = 'red'; }, /decision choice must be offered/],
  [(flow) => { flow[1].message.decision.choice = 'green'; }, /decision operation payload choice/],
  [(flow) => { delete flow[1].message.decision; }, undefined],
  [(flow) => { flow[1].message.decision = { text: 'Blue' }; }, undefined],
  [(flow) => { flow[1].message.decision.scope = 'permanent'; }, undefined],
  [(flow) => { flow[1].message.caller.kind = 'source'; }, undefined],
  [(flow) => { flow[1].message.target.expiresAt = '2030-01-02T00:00:00Z'; }, /decision target expiry/],
  [(flow) => { flow[2].message.target.occurrence = 'ask-other'; }, /decision operation target occurrence/],
  [(flow) => { flow[1].message.target.key.occurrence = 'ask-other'; flow[2].message.target.occurrence = 'ask-other'; }, /decision target occurrence/],
]) {
  const flow = read('decision');
  mutate(flow);
  assert.throws(() => check(flow, flows.decision), reason);
}
console.log('Flow identity, choice, owner, sequence and cursor properties passed 1000 cases each.');
