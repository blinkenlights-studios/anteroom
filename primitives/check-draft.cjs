const assert = require('node:assert/strict');
const Ajv = require('ajv');
const schema = require('./draft.v1.schema.json');
const reply = require('./examples/draft.json');
const validate = new Ajv({ strict: false }).compile(schema);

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
for (const field of ['question', 'askId', 'occurrence']) {
  const invalidReply = structuredClone(reply);
  delete invalidReply[field];
  assert.equal(validate(invalidReply), false, `reply without ${field}`);
  const invalidFollowUp = { ...followUp, [field]: reply[field] };
  assert.equal(validate(invalidFollowUp), false, `follow-up with ${field}`);
}
console.log('Reviewed follow-up and reply draft binding cases passed.');
