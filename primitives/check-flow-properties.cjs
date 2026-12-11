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

// PR 77 review: voice must not reach a different reply occurrence or field.
for (const field of ['fieldId', 'askId', 'occurrence']) {
  const flow = read('voice');
  for (const step of flow.slice(0, 2)) Object.assign(step.message.binding, { askId: 'ask-1', occurrence: 'occurrence-1' });
  Object.assign(flow[2].message, { kind: 'reply', question: 'Which option?', askId: 'ask-1', occurrence: 'occurrence-1' });
  check(flow, flows.voice);
  flow[2].message[field] = `other-${field}`;
  assert.throws(() => check(flow, flows.voice), /voice bound/, `voice must reject a different ${field}`);
}
// PR 77 re-review: each voice assertion must reject its own mismatch.
for (const [index, field, value, reason] of [
  [1, 'utteranceId', 'utterance-2', /voice utterance ID/],
  [2, 'session', 'session-2', /voice bound session/],
  [2, 'recipient', 'source-2', /voice bound recipient/],
  [2, 'text', 'Different text.', /voice recognized text/],
  [2, 'reviewed', true, /voice result stays unreviewed/],
]) {
  const flow = read('voice');
  flow[index].message[field] = value;
  assert.throws(() => check(flow, flows.voice), reason);
}
const missingVoiceField = read('voice');
delete missingVoiceField[2].message.fieldId;
assert.throws(() => check(missingVoiceField, flows.voice), /voice bound field ID required/);
const followUpWithAsk = read('voice');
for (const step of followUpWithAsk.slice(0, 2)) Object.assign(step.message.binding, { askId: 'ask-1', occurrence: 'occurrence-1' });
assert.throws(() => check(followUpWithAsk, flows.voice), /voice bound askId/);
fc.assert(fc.property(fc.stringMatching(/^[a-z0-9]{1,12}$/), fc.constantFrom('fieldId', 'askId', 'occurrence'), (id, field) => {
  const flow = read('voice');
  for (const step of flow.slice(0, 2)) Object.assign(step.message.binding, { askId: 'ask-1', occurrence: 'occurrence-1' });
  Object.assign(flow[2].message, { kind: 'reply', question: 'Which option?', askId: 'ask-1', occurrence: 'occurrence-1' });
  flow[2].message[field] = id;
  if (id === flow[1].message.binding[field]) check(flow, flows.voice);
  else assert.throws(() => check(flow, flows.voice), /voice bound/);
}), { seed: 20261225, numRuns: 1000 });

const voiceBindingArb = fc.record({
  u1: fc.constantFrom('utterance-1', 'utterance-2'),
  u2: fc.constantFrom('utterance-1', 'utterance-2'),
  f1: fc.constantFrom('follow-up-text', 'other-field'),
  f2: fc.constantFrom('follow-up-text', 'other-field'),
  v1: fc.integer({ min: 0, max: 3 }),
  v2: fc.integer({ min: 0, max: 3 }),
  rev: fc.integer({ min: 0, max: 3 }),
  s1: fc.constantFrom('session-1', 'session-2'),
  s2: fc.constantFrom('session-1', 'session-2'),
  dSession: fc.constantFrom('session-1', 'session-2'),
  r1: fc.constantFrom('source-1', 'source-2'),
  r2: fc.constantFrom('source-1', 'source-2'),
  dRecipient: fc.constantFrom('source-1', 'source-2'),
  tFinal: fc.constantFrom('Checking in.', 'Different text.'),
  tDraft: fc.constantFrom('Checking in.', 'Different text.'),
  reviewed: fc.boolean(),
});
fc.assert(fc.property(voiceBindingArb, (input) => {
  const flow = read('voice');
  flow[0].message.utteranceId = input.u1;
  flow[1].message.utteranceId = input.u2;
  flow[0].message.binding.fieldId = input.f1;
  flow[1].message.binding.fieldId = input.f2;
  flow[2].message.fieldId = input.f2;
  flow[0].message.binding.fieldVersion = input.v1;
  flow[1].message.binding.fieldVersion = input.v2;
  flow[2].message.revision = input.rev;
  flow[0].message.binding.session = input.s1;
  flow[1].message.binding.session = input.s2;
  flow[2].message.session = input.dSession;
  flow[0].message.binding.recipient = input.r1;
  flow[1].message.binding.recipient = input.r2;
  flow[2].message.recipient = input.dRecipient;
  flow[1].message.text = input.tFinal;
  flow[2].message.text = input.tDraft;
  flow[2].message.reviewed = input.reviewed;

  const valid = input.u1 === input.u2
    && input.f1 === input.f2
    && input.v1 === input.v2 && input.v2 === input.rev
    && input.s1 === input.s2 && input.s2 === input.dSession
    && input.r1 === input.r2 && input.r2 === input.dRecipient
    && input.tFinal === input.tDraft
    && input.reviewed === false;
  if (valid) check(flow, flows.voice);
  else assert.throws(() => check(flow, flows.voice));
}), { seed: 20261224, numRuns: 1000 });
console.log('Flow identity, choice, owner, sequence, cursor and voice-binding properties passed 1000 cases each.');
