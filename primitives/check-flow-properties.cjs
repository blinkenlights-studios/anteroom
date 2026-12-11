const assert = require('node:assert/strict');
const fc = require('fast-check');
const { check, flows, read, schemas } = require('./check-flows.cjs');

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

fc.assert(fc.property(
  fc.boolean(),
  fc.constantFrom('local', 'remote', 'relay'),
  fc.boolean(),
  fc.constantFrom('read-only', 'control'),
  fc.constantFrom('read', 'change'),
  (revoked, transportKind, revocationChecked, mode, action) => {
    const flow = read('relay-transport');
    flow[0].message.revoked = revoked;
    flow[0].message.mode = mode;
    flow[2].message.transportKind = transportKind;
    flow[2].message.revocationChecked = revocationChecked;
    flow[2].message.mode = mode;
    flow[2].message.action = action;
    const ok = !revoked && (transportKind === 'local' || revocationChecked) && !(mode === 'read-only' && action === 'change') && !(transportKind === 'relay' && action === 'change');
    if (ok) check(flow, flows['relay-transport']);
    else assert.throws(() => check(flow, flows['relay-transport']));
  },
), { seed: 20261223, numRuns: 1000 });

const idArb = fc.stringMatching(/^[a-z0-9][a-z0-9-]{0,15}$/);
const maybe = (expected) => fc.oneof(fc.constant(expected), fc.constant(expected), idArb);
fc.assert(fc.property(
  maybe('device-1'), maybe('env-1'), maybe('receipt-1'), maybe('ask-pickup'),
  fc.integer({ min: 0, max: 1000 }), fc.integer({ min: 0, max: 1000 }),
  (deviceId, envelopeId, receiptId, scope, before, after) => {
    const flow = read('relay-transport');
    flow[3].message.deviceId = deviceId;
    flow[3].message.envelopeId = envelopeId;
    flow[3].message.receiptId = receiptId;
    flow[3].message.scope = scope;
    flow[1].message.cursor = before;
    flow[3].message.cursor = after;
    const ok = deviceId === 'device-1' && envelopeId === 'env-1' && receiptId === 'receipt-1'
      && scope === 'ask-pickup' && after > before;
    if (ok) check(flow, flows['relay-transport']);
    else assert.throws(() => check(flow, flows['relay-transport']));
  },
), { seed: 20261224, numRuns: 1000 });

fc.assert(fc.property(
  fc.constantFrom('stored', 'displayed', 'collected', 'expired', 'delivered', ''),
  fc.boolean(),
  (state, hasCommand) => {
    const envelope = read('relay-transport')[1].message;
    envelope.state = state;
    if (hasCommand) envelope.command = 'approve';
    const valid = ['stored', 'displayed', 'collected', 'expired'].includes(state) && !hasCommand;
    assert.equal(schemas['relay-envelope'](envelope), valid);
  },
), { seed: 20261225, numRuns: 1000 });

console.log('Flow identity, choice, owner, sequence, cursor and relay-transport properties passed 1000 cases each.');

// PR 76 review: relay payloads contain only a cursor, collected fields remain unchanged, and expiry is a timestamp.
const relayCase = process.env.RELAY_CASE;
if (!relayCase || relayCase === 'command') {
  const flow = read('relay-transport');
  flow[2].message.payload = { command: 'approve' };
  assert.throws(() => check(flow, flows['relay-transport']), /transport:/);
}
if (!relayCase || relayCase === 'binding') {
  for (const [key, value] of Object.entries({ sealedPayload: 'other-sealed-bytes', expiresAt: '2999-01-01T00:00:00Z', askId: 'another-ask' })) {
    if (process.env.RELAY_FIELD && process.env.RELAY_FIELD !== key) continue;
    const flow = read('relay-transport');
    flow[3].message[key] = value;
    assert.throws(() => check(flow, flows['relay-transport']), new RegExp(`relay ${key}`));
  }
}
if (!relayCase || relayCase === 'expiry') {
  const flow = read('relay-transport');
  flow[1].message.expiresAt = flow[3].message.expiresAt = 'not-a-date';
  assert.throws(() => check(flow, flows['relay-transport']), /relay-envelope:/);
}
fc.assert(fc.property(fc.stringMatching(/^[a-z]{1,12}$/).filter((key) => key !== 'cursor'), (key) => {
  const message = read('relay-transport')[2].message; message.payload = { cursor: 1, [key]: 'approve' };
  assert.equal(schemas.transport(message), false);
}), { seed: 20261226, numRuns: 1000 });
fc.assert(fc.property(fc.constantFrom('sealedPayload', 'expiresAt', 'askId'), fc.boolean(), (key, changed) => {
  const flow = read('relay-transport'); if (changed) flow[3].message[key] = key === 'expiresAt' ? '2999-01-01T00:00:00Z' : 'other';
  if (changed) assert.throws(() => check(flow, flows['relay-transport'])); else check(flow, flows['relay-transport']);
}), { seed: 20261227, numRuns: 1000 });
fc.assert(fc.property(fc.stringMatching(/^[a-z]{1,12}$/), (expiry) => {
  const envelope = read('relay-transport')[1].message; envelope.expiresAt = expiry; assert.equal(schemas['relay-envelope'](envelope), false);
}), { seed: 20261228, numRuns: 1000 });

// PR 76 re-review: relay cursors fit safe integers.
for (const value of [9007199254740992, 1e300]) {
  const flow = read('relay-transport'); flow[1].message.cursor = value; flow[2].message.payload.cursor = value;
  assert.equal(schemas['relay-envelope'](flow[1].message), false, 'envelope cursor'); assert.equal(schemas.transport(flow[2].message), false, 'transport cursor');
}
fc.assert(fc.property(fc.integer({ min: 0, max: 100000 }), fc.boolean(), (delta, tooLarge) => {
  const value = tooLarge ? 9007199254740992 + delta : 9007199254740991 - delta;
  const flow = read('relay-transport'); flow[1].message.cursor = value; flow[2].message.payload.cursor = value;
  assert.equal(schemas['relay-envelope'](flow[1].message), !tooLarge); assert.equal(schemas.transport(flow[2].message), !tooLarge);
}), { seed: 20261229, numRuns: 1000 });
