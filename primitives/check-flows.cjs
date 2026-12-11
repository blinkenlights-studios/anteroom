const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const Ajv = require('ajv');
const { semanticErrors } = require('./semantic-rules.cjs');
const { draftChoiceBindingErrors } = require('./draft-choice-binding.cjs');

const root = path.resolve(__dirname, '..');
const ajv = new Ajv({ allErrors: true, strict: false });
require('ajv-formats')(ajv);
for (const dir of ['primitives', 'contracts']) {
  for (const name of fs.readdirSync(path.join(root, dir))) {
    if (!name.endsWith('.v1.schema.json')) continue;
    const file = path.join(root, dir, name);
    ajv.addSchema(JSON.parse(fs.readFileSync(file, 'utf8')), pathToFileURL(file).href);
  }
}
const contractSchemas = new Set(['snapshot', 'relay-envelope', 'transport']);
const schemas = Object.fromEntries(['event', 'ask', 'item', 'draft', 'operation', 'snapshot', 'device', 'relay-envelope', 'transport'].map((name) => {
  const dir = contractSchemas.has(name) ? 'contracts' : 'primitives';
  return [name, ajv.getSchema(pathToFileURL(path.join(root, dir, `${name}.v1.schema.json`)).href)];
}));
const read = (name) => JSON.parse(fs.readFileSync(path.join(__dirname, 'flows', `${name}.json`), 'utf8'));

function validateSteps(flow, types) {
  assert.deepEqual(flow.map((step) => step.schema), types, 'step order');
  for (const { schema, message } of flow) {
    assert.ok(schemas[schema](message), `${schema}: ${JSON.stringify(schemas[schema].errors)}`);
    assert.deepEqual(semanticErrors(message, schema), [], `${schema}: semantic contract failure`);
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
  } else if (types[0] === 'snapshot') {
    const owners = Object.keys(first.cursor);
    assert.equal(owners.length, 1);
    assert.deepEqual(Object.keys(second.cursor).sort(), owners.sort());
    for (const owner of owners) assert.ok(second.cursor[owner] > first.cursor[owner], 'cursor must advance');
    assert.deepEqual(first.items, second.items);
  } else if (types[0] === 'device') {
    assert.equal(first.revoked, false, 'revoked device must be refused');
    assert.equal(second.deviceId, first.id, 'envelope device');
    assert.equal(second.state, 'stored');
    assert.equal(third.deviceId, first.id, 'transport device');
    assert.equal(third.mode, first.mode, 'transport mode');
    assert.equal(third.envelopeId, second.envelopeId, 'transport envelope');
    assert.equal(third.envelopeVersion, second.version, 'envelope version');
    assert.equal(fourth.deviceId, second.deviceId, 'collection device');
    assert.equal(fourth.envelopeId, second.envelopeId, 'collected envelope');
    assert.equal(fourth.receiptId, second.receiptId, 'relay receipt');
    assert.equal(fourth.scope, second.scope, 'relay scope');
    for (const key of ['sealedPayload', 'expiresAt', 'askId']) assert.equal(fourth[key], second[key], `relay ${key}`);
    assert.equal(fourth.state, 'collected');
    assert.ok(fourth.cursor > second.cursor, 'relay cursor must advance');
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
  intake: ['event', 'ask', 'item', 'draft', 'operation', 'event'],
  snapshots: ['snapshot', 'snapshot'],
  delivery: ['draft', 'operation', 'event'],
  'relay-transport': ['device', 'relay-envelope', 'transport', 'relay-envelope'],
};
for (const [name, types] of Object.entries(flows)) {
  check(read(name), types);
  const broken = read(`${name}-broken`);
  validateSteps(broken, types);
  const reasons = {
    intake: /intake ask ID/,
    snapshots: /cursor must advance/,
    delivery: /delivery receipt ID/,
    'relay-transport': /relay receipt/,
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

module.exports = { check, flows, read, schemas };
