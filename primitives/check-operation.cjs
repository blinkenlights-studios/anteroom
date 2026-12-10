const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const Ajv = require('ajv');
const source = require('./examples/operation.json');
const ajv = new Ajv({ strict: false });
for (const name of ['ask.v1.schema.json', 'delivery-level.v1.schema.json', 'operation.v1.schema.json']) {
  const filePath = path.resolve(__dirname, name);
  ajv.addSchema(require(filePath), pathToFileURL(filePath).href);
}
const operationUri = pathToFileURL(path.resolve(__dirname, 'operation.v1.schema.json')).href;
const validate = ajv.getSchema(operationUri);

// The follow-up and source-route contracts require distinct operation bindings.
const followUp = {
  version: 1,
  id: 'operation-2',
  action: 'follow-up',
  draftHash: 'draft-hash-2',
  target: { source: 'source-1', account: 'account-1', object: 'session-1', session: 'session-1' },
  payload: { text: 'Please continue.' },
  state: 'recorded',
};
assert.equal(validate(followUp), true, JSON.stringify(validate.errors));
const withoutSession = structuredClone(followUp);
delete withoutSession.target.session;
assert.equal(validate(withoutSession), false, 'follow-up without a session');
for (const field of ['sourceContext', 'occurrence']) {
  const invalid = structuredClone(followUp);
  if (field === 'sourceContext') invalid.sourceContext = source.sourceContext;
  else invalid.target.occurrence = 'ask-1';
  assert.equal(validate(invalid), false, `follow-up with ${field}`);
}
const failures = [];
for (const action of ['reply', 'card act', 'task message', 'steer', 'approval decision']) {
  const operation = structuredClone(source);
  operation.action = action;
  if (action === 'reply') Object.assign(operation.target, { session: 'session-1', returnPath: 'route-1' });
  assert.equal(validate(operation), true, `${action}: ${JSON.stringify(validate.errors)}`);
  for (const field of ['offer', 'lifecycle', 'options', 'answers', 'reviewRevision', 'expiresAt', 'canonicalHash']) {
    const invalid = structuredClone(operation);
    delete invalid.sourceContext[field];
    if (validate(invalid)) failures.push(`${action} without ${field}`);
  }
  for (const field of ['sourceContext', 'occurrence']) {
    const invalid = structuredClone(operation);
    if (field === 'sourceContext') delete invalid.sourceContext;
    else delete invalid.target.occurrence;
    if (validate(invalid)) failures.push(`${action} without ${field}`);
  }
}
assert.deepEqual(failures, [], 'source operations must retain their bindings');
console.log('Follow-up and all five source action binding cases passed.');
