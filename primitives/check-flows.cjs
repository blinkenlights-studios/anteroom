const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const Ajv = require('ajv');
const { semanticErrors } = require('./semantic-rules.cjs');
const { draftChoiceBindingErrors } = require('./draft-choice-binding.cjs');

const root = path.resolve(__dirname, '..');
const ajv = new Ajv({ allErrors: true, strict: false });
require("ajv-formats")(ajv, ["date-time"]);
for (const dir of ['primitives', 'contracts']) {
  for (const name of fs.readdirSync(path.join(root, dir))) {
    if (!name.endsWith('.v1.schema.json')) continue;
    const file = path.join(root, dir, name);
    ajv.addSchema(JSON.parse(fs.readFileSync(file, 'utf8')), pathToFileURL(file).href);
  }
}
const contractSchemas = new Set(['snapshot', 'sync-message', 'decision-envelope', 'relay-envelope', 'transport', 'voice-message']);
const schemas = Object.fromEntries(['event', 'ask', 'item', 'draft', 'operation', 'device', ...contractSchemas].map((name) => {
  const dir = contractSchemas.has(name) ? 'contracts' : 'primitives';
  return [name, ajv.getSchema(pathToFileURL(path.join(root, dir, `${name}.v1.schema.json`)).href)];
}));
const read = (name) => JSON.parse(fs.readFileSync(path.join(__dirname, 'flows', `${name}.json`), 'utf8'));

function validateSteps(flow, types) {
  assert.deepEqual(flow.map((step) => step.schema), types, 'step order');
  for (const [index, { schema, message }] of flow.entries()) {
    assert.ok(schemas[schema](message), `${schema}: ${JSON.stringify(schemas[schema].errors)}`);
    const previous = flow[index - 1];
    const context = schema === 'sync-message' && previous && previous.schema === schema
      && previous.message.owner === message.owner ? { previousCursor: previous.message.cursor } : undefined;
    assert.deepEqual(semanticErrors(message, schema, context), [], `${schema}: semantic contract failure`);
  }
}

function check(flow, types) {
  validateSteps(flow, types);
  const [first, second, third, fourth, fifth, sixth] = flow.map((step) => step.message);
  if (types[0] === 'event') {
    assert.equal(first.kind, 'question');
    assert.equal(first.source, second.source);
    assert.equal(first.owner, second.owner, 'intake owner');
    assert.equal(first.object, second.sessionId);
    assert.equal(first.revision, second.revision);
    assert.equal(first.payload.question, second.title);
    assert.deepEqual(first.payload.options, second.options);
    for (const key of ['source', 'account', 'object', 'occurrence']) assert.equal(first[key], third.key[key]);
    assert.equal(third.kind, 'ask');
    assert.equal(third.askId, second.id, 'intake ask ID');
    assert.equal(third.revision, second.revision);
    assert.equal(fourth.askId, second.id);
    assert.equal(fourth.occurrence, third.key.occurrence);
    assert.equal(fourth.session, second.sessionId);
    assert.equal(fourth.recipient, second.source);
    assert.equal(fourth.question, second.title);
    assert.equal(fourth.expiresAt, second.expiresAt);
    assert.equal(fourth.reviewed, true);
    assert.deepEqual(draftChoiceBindingErrors(fourth, fifth), [], 'reviewed choice binding');
    assert.equal(fifth.sourceContext.offer, second.id);
    assert.equal(fifth.sourceContext.lifecycle, 'open');
    assert.equal(fifth.sourceContext.reviewRevision, second.revision);
    assert.equal(fifth.sourceContext.expiresAt, second.expiresAt);
    assert.deepEqual(fifth.sourceContext.options, second.options);
    assert.ok(second.options.some((option) => option.id === fifth.payload.choice), 'choice must be offered');
    assert.equal(fifth.sourceContext.answers.choice, fifth.payload.choice);
    for (const key of ['source', 'account', 'object', 'occurrence']) assert.equal(fifth.target[key], third.key[key]);
    assert.equal(fifth.state, 'recorded');
    assert.equal(sixth.payload.operationId, fifth.id);
    assert.equal(sixth.kind, 'receipt');
    assert.equal(sixth.owner, first.owner, 'receipt owner');
    assert.ok(sixth.ownerSequence > first.ownerSequence, 'owner sequence must advance');
    assert.equal(sixth.payload.deliveryLevel, 'picked up');
    for (const key of ['source', 'account', 'object', 'occurrence']) assert.equal(sixth[key], third.key[key]);
  } else if (types[0] === 'ask') {
    assert.equal(second.target.askId, first.id, 'decision ask ID');
    assert.equal(second.target.key.source, first.source);
    assert.deepEqual(third.target, second.target.key);
    assert.equal(second.operationId, third.id);
    assert.equal(third.action, 'card act');
    assert.equal(third.sourceContext.offer, first.id);
    assert.deepEqual(third.sourceContext.options, first.options);
    assert.equal(third.sourceContext.reviewRevision, first.revision);
    assert.equal(second.target.revision, first.revision);
    assert.equal(second.target.expiresAt, first.expiresAt);
    assert.equal(third.sourceContext.expiresAt, first.expiresAt);
    assert.equal(second.decision.choice, third.payload.choice);
    assert.equal(second.decision.choice, third.sourceContext.answers.choice);
  } else if (types[0] === 'voice-message') {
    assert.equal(first.kind, 'begin');
    assert.equal(second.kind, 'final');
    assert.equal(first.utteranceId, second.utteranceId);
    assert.deepEqual(first.binding, second.binding);
    assert.equal(first.binding.fieldVersion, third.revision, 'voice field version');
    for (const key of ['fieldId', 'session', 'recipient', 'askId', 'occurrence']) {
      assert.equal(first.binding[key], third[key]);
    }
    assert.equal(third.text, second.text);
    assert.equal(third.reviewed, false);
  } else if (types[0] === 'device') {
    assert.equal(first.revoked, false);
    assert.equal(second.deviceId, first.id);
    assert.equal(third.deviceId, first.id);
    assert.equal(third.transportKind, 'relay');
    assert.equal(third.envelopeId, second.envelopeId);
    assert.equal(third.envelopeVersion, second.version);
    assert.equal(third.payload.cursor, second.cursor);
    assert.equal(second.state, 'stored');
    assert.equal(fourth.state, 'collected');
    assert.ok(fourth.cursor > second.cursor);
    assert.equal(fourth.receiptId, second.receiptId, 'relay receipt ID');
    assert.deepEqual(fourth, { ...second, state: 'collected', cursor: fourth.cursor });
  } else if (types[0] === 'snapshot') {
    const owners = Object.keys(first.cursor);
    assert.equal(owners.length, 1);
    assert.deepEqual(Object.keys(second.cursor).sort(), owners.sort());
    for (const owner of owners) assert.ok(second.cursor[owner] > first.cursor[owner], 'cursor must advance');
    assert.deepEqual(first.items, second.items);
  } else if (types[0] === 'sync-message') {
    assert.equal(second.owner, first.owner, 'sync owner must stay fixed');
  } else {
    assert.equal(first.kind, 'follow-up');
    assert.equal(first.reviewed, true);
    assert.equal(second.action, 'follow-up');
    assert.equal(second.draftHash, first.hash);
    assert.equal(second.target.session, first.session);
    assert.equal(second.target.source, first.recipient);
    assert.equal(second.payload.text, first.text);
    assert.equal(second.state, 'recorded');
    assert.equal(second.deliveryLevel, 'recorded');
    assert.equal(third.kind, 'receipt');
    assert.equal(third.payload.operationId, second.id, 'delivery receipt ID');
    assert.equal(second.target.session, third.object);
    for (const key of ['source', 'account', 'object']) assert.equal(third[key], second.target[key]);
    assert.equal(third.payload.deliveryLevel, 'picked up');
  }
}

const flows = {
  decision: ['ask', 'decision-envelope', 'operation'],
  voice: ['voice-message', 'voice-message', 'draft'],
  'relay-transport': ['device', 'relay-envelope', 'transport', 'relay-envelope'],
  intake: ['event', 'ask', 'item', 'draft', 'operation', 'event'],
  snapshots: ['snapshot', 'snapshot'],
  delivery: ['draft', 'operation', 'event'],
  sync: ['sync-message', 'sync-message'],
};
for (const [name, types] of Object.entries(flows)) {
  check(read(name), types);
  const broken = read(`${name}-broken`);
  validateSteps(broken, types);
  const reasons = {
    decision: /decision ask ID/,
    voice: /voice field version/,
    'relay-transport': /relay receipt ID/,
    intake: /intake ask ID/,
    snapshots: /cursor must advance/,
    delivery: /delivery receipt ID/,
    sync: /sync owner must stay fixed/,
  };
  assert.throws(() => check(broken, types), reasons[name], `${name} broken copy must fail for its intended reason`);
  console.log(`${name}: valid flow passed; broken flow rejected`);
}

for (const [name, reason] of Object.entries({
  'owner-broken': /receipt owner/,
  'sequence-broken': /owner sequence must advance/,
  'choice-broken': /reviewed choice binding/,
  'hash-broken': /reviewed choice binding/,
})) {
  const broken = read(name);
  validateSteps(broken, flows.intake);
  assert.throws(() => check(broken, flows.intake), reason, `${name} must fail for its intended reason`);
  console.log(`${name}: intended binding rejected`);
}

module.exports = { check, flows, read };
