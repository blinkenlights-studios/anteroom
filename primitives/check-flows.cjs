const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const Ajv = require('ajv');

const root = path.resolve(__dirname, '..');
const ajv = new Ajv({ allErrors: true, strict: false });
for (const dir of ['primitives', 'contracts']) {
  for (const name of fs.readdirSync(path.join(root, dir))) {
    if (!name.endsWith('.v1.schema.json')) continue;
    const file = path.join(root, dir, name);
    ajv.addSchema(JSON.parse(fs.readFileSync(file, 'utf8')), pathToFileURL(file).href);
  }
}
const schemas = Object.fromEntries(['event', 'ask', 'item', 'draft', 'operation', 'snapshot'].map((name) => {
  const dir = name === 'snapshot' ? 'contracts' : 'primitives';
  return [name, ajv.getSchema(pathToFileURL(path.join(root, dir, `${name}.v1.schema.json`)).href)];
}));
const read = (name) => JSON.parse(fs.readFileSync(path.join(__dirname, 'flows', `${name}.json`), 'utf8'));

function check(flow, types) {
  assert.deepEqual(flow.map((step) => step.schema), types, 'step order');
  for (const { schema, message } of flow) {
    assert.ok(schemas[schema](message), `${schema}: ${JSON.stringify(schemas[schema].errors)}`);
  }
  const [first, second, third, fourth, fifth, sixth] = flow.map((step) => step.message);
  if (types[0] === 'event') {
    assert.equal(first.kind, 'question');
    assert.equal(first.source, second.source);
    assert.equal(first.object, second.sessionId);
    assert.equal(first.revision, second.revision);
    assert.equal(first.payload.question, second.title);
    assert.deepEqual(first.payload.options, second.options);
    for (const key of ['source', 'account', 'object', 'occurrence']) assert.equal(first[key], third.key[key]);
    assert.equal(third.kind, 'ask');
    assert.equal(third.askId, second.id);
    assert.equal(third.revision, second.revision);
    assert.equal(fourth.askId, second.id);
    assert.equal(fourth.occurrence, third.key.occurrence);
    assert.equal(fourth.session, second.sessionId);
    assert.equal(fourth.recipient, second.source);
    assert.equal(fourth.question, second.title);
    assert.equal(fourth.expiresAt, second.expiresAt);
    assert.equal(fourth.reviewed, true);
    assert.equal(fifth.draftHash, fourth.hash);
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
    assert.equal(sixth.payload.deliveryLevel, 'picked up');
    for (const key of ['source', 'account', 'object', 'occurrence']) assert.equal(sixth[key], third.key[key]);
  } else if (types[0] === 'snapshot') {
    const owners = Object.keys(first.cursor);
    assert.equal(owners.length, 1);
    assert.deepEqual(Object.keys(second.cursor).sort(), owners.sort());
    for (const owner of owners) assert.ok(second.cursor[owner] > first.cursor[owner], 'cursor must advance');
    assert.deepEqual(first.items, second.items);
  } else {
    assert.equal(first.state, 'recorded');
    assert.equal(first.deliveryLevel, 'recorded');
    assert.equal(second.kind, 'receipt');
    assert.equal(second.payload.operationId, first.id);
    assert.equal(first.action, 'follow-up');
    assert.equal(first.target.session, second.object);
    for (const key of ['source', 'account', 'object']) assert.equal(second[key], first.target[key]);
    assert.equal(second.payload.deliveryLevel, 'picked up');
  }
}

const flows = {
  intake: ['event', 'ask', 'item', 'draft', 'operation', 'event'],
  snapshots: ['snapshot', 'snapshot'],
  delivery: ['operation', 'event'],
};
for (const [name, types] of Object.entries(flows)) {
  check(read(name), types);
  assert.throws(() => check(read(`${name}-broken`), types), undefined, `${name} broken copy must fail`);
  console.log(`${name}: valid flow passed; broken flow rejected`);
}

module.exports = { check, flows, read };
