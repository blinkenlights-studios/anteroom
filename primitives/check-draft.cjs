const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const Ajv = require('ajv');
const schema = require('./draft.v1.schema.json');
const reply = require('./examples/draft.json');
const ajv = new Ajv({ strict: false });
const askPath = path.resolve(__dirname, 'ask.v1.schema.json');
const draftPath = path.resolve(__dirname, 'draft.v1.schema.json');
ajv.addSchema(require(askPath), pathToFileURL(askPath).href);
ajv.addSchema(schema, pathToFileURL(draftPath).href);
const validate = ajv.getSchema(pathToFileURL(draftPath).href);

// The follow-up contract describes a new turn without a pending ask.
const followUp = {
  version: 1,
  kind: 'follow-up',
  session: 'session-1',
  recipient: 'source-1',
  text: 'Please continue.',
  revision: 1,
  hash: 'hash-2',
  expiresAt: '2030-01-01T00:00:00Z',
  reviewed: true,
};
assert.equal(validate(followUp), true, JSON.stringify(validate.errors));
assert.equal(validate(reply), true, JSON.stringify(validate.errors));
const freeTextReply = structuredClone(reply);
delete freeTextReply.choice;
assert.equal(validate(freeTextReply), true, 'reply without a selected choice');
for (const field of ['question', 'askId', 'occurrence']) {
  const invalidReply = structuredClone(reply);
  delete invalidReply[field];
  assert.equal(validate(invalidReply), false, `reply without ${field}`);
  const invalidFollowUp = { ...followUp, [field]: reply[field] };
  assert.equal(validate(invalidFollowUp), false, `follow-up with ${field}`);
}
assert.equal(validate({ ...followUp, choice: 'blue' }), false, 'follow-up with a selected choice');
console.log('Reviewed follow-up and reply drafts, including optional choices, passed.');
