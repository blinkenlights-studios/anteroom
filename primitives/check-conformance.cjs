const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const Ajv = require('ajv');
const fc = require('fast-check');
const { hasUniqueOptionIds, answerIsOffered, semanticErrors } = require('./semantic-rules.cjs');
const {
  DRAFT_CHOICE_BINDING_ERROR,
  DRAFT_HASH_BINDING_ERROR,
  draftChoiceBindingErrors,
} = require('./draft-choice-binding.cjs');

const projectRoot = path.resolve(__dirname, '..');
const examplesDir = path.join(__dirname, 'examples');
const invalidDir = path.join(examplesDir, 'invalid');
const schemaSuffix = '.v1.schema.json';
const optionIdArb = fc.stringMatching(/^[a-z0-9][a-z0-9-]{0,62}$/);
const optionArb = fc.record({
  id: optionIdArb,
  label: fc.string({ minLength: 1, maxLength: 24 }),
});

function listFiles(directory) {
  return fs.readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const entryPath = path.join(directory, entry.name);
    return entry.isDirectory() ? listFiles(entryPath) : [entryPath];
  });
}

function readJson(filePath) {
  return JSON.parse(fs.readFileSync(filePath, 'utf8'));
}

function cloneJson(value) {
  return JSON.parse(JSON.stringify(value));
}

function idsArePairwiseDistinct(options) {
  return options.every((option, index) => (
    options.slice(index + 1).every((later) => later.id !== option.id)
  ));
}

function assertProperty(property, parameters, intent) {
  try {
    fc.assert(property, parameters);
  } catch (error) {
    throw new Error(`Approved specification rule failed: ${intent}\n${error.message}`);
  }
}

function runSemanticProperties() {
  const runs = Number(process.env.CONFORMANCE_PROPERTY_RUNS || 1000);
  assert.ok(Number.isInteger(runs) && runs > 0, 'CONFORMANCE_PROPERTY_RUNS must be a positive integer');

  const uniqueLists = fc.uniqueArray(optionIdArb, { maxLength: 12 }).map((ids) => (
    ids.map((id, index) => ({ id, label: `Option ${index}` }))
  ));
  const duplicateLists = fc.tuple(optionArb, fc.array(optionArb, { maxLength: 10 })).map(([first, rest]) => (
    [first, ...rest, { id: first.id, label: 'Different label' }]
  ));
  const offeredAnswers = fc.array(optionArb, { minLength: 1, maxLength: 12 }).chain((options) => (
    fc.constantFrom(...options.map((option) => option.id)).map((answerId) => ({ options, answerId }))
  ));
  const absentAnswers = fc.tuple(fc.array(optionArb, { maxLength: 12 }), optionIdArb)
    .filter(([options, answerId]) => !options.some((option) => option.id === answerId))
    .map(([options, answerId]) => ({ options, answerId }));

  assertProperty(
    fc.property(uniqueLists, (options) => (
      hasUniqueOptionIds(options) === idsArePairwiseDistinct(options)
    )),
    { numRuns: runs, seed: 20261211 },
    'option IDs are unique within each offered list',
  );
  assertProperty(
    fc.property(duplicateLists, (options) => (
      hasUniqueOptionIds(options) === idsArePairwiseDistinct(options)
    )),
    { numRuns: runs, seed: 20261212 },
    'option IDs are unique within each offered list',
  );
  assertProperty(
    fc.property(offeredAnswers, ({ options, answerId }) => (
      answerIsOffered(options, answerId) === new Set(options.map((option) => option.id)).has(answerId)
    )),
    { numRuns: runs, seed: 20261213 },
    'typed choice answers refer to an option offered by that operation',
  );
  assertProperty(
    fc.property(absentAnswers, ({ options, answerId }) => (
      answerIsOffered(options, answerId) === new Set(options.map((option) => option.id)).has(answerId)
    )),
    { numRuns: runs, seed: 20261214 },
    'typed choice answers refer to an option offered by that operation',
  );

  const validateMessage = ajv.getSchema(schemas.find(s => s.stem === 'agent-message').uri);
  const message = readJson(path.join(examplesDir, 'agent-message.json'));
  for (const bad of [{from: 'president'}, {version: 2}, {to: {}}, {expiresAt: 'never'},
    {body: ' '}, {body: 'a\0b'}, {kind: 'approve'}, {urgency: 'interrupt'}, {role: 'admin'},
    {delivery: 'blocked'}, {delivery: 'failed'}, {routeError: 'Hermes turn failed'},
    {retryAt: 0}, {pickedUp: true}, {binding: 'other'}, {answered: true},
    {answerId: 'finding'}, {answerBody: 'Invented reply'}, {presidentAnswer: 'Invented reply'}]) {
    assert.equal(validateMessage({...message, ...bad}), false);
  }
  assert.equal(validateMessage({...message, to: {goal: message.goalId}, kind: 'commission'}), true);
  const validateItem = ajv.getSchema(schemas.find(s => s.stem === 'item').uri);
  const note = { ...readJson(path.join(examplesDir, 'item.json')), kind: 'note', lastMessage: 'Update' };
  assert.equal(validateItem(note), false, 'a note cannot have an ask ID');
  delete note.askId;
  assert.equal(validateItem(note), true, 'a note is display-only');
  const askExample = readJson(path.join(examplesDir, 'ask.json'));
  const eventExample = readJson(path.join(examplesDir, 'event.json'));
  const operationExample = readJson(path.join(examplesDir, 'operation.json'));
  const mailboxExample = readJson(path.join(examplesDir, 'mailbox.json'));
  const eventSchema = schemas.find((schema) => schema.stem === 'event');
  assert.ok(eventSchema, 'The EventV1 schema must be registered');
  const validateEvent = ajv.getSchema(eventSchema.uri);
  const ownerArb = fc.oneof(
    fc.string({ minLength: 1, maxLength: 12 }),
    fc.constant(''),
    fc.integer({ min: -2, max: 2 }),
    fc.boolean(),
    fc.constant(null),
  );
  const ownerSequenceArb = fc.oneof(
    fc.integer({ min: -10, max: 10 }),
    fc.constant(1.5),
    fc.string({ maxLength: 4 }),
    fc.boolean(),
    fc.constant(null),
  );
  assertProperty(
    fc.property(
      ownerArb,
      ownerSequenceArb,
      fc.boolean(),
      fc.boolean(),
      (owner, ownerSequence, ownerPresent, sequencePresent) => {
        const event = cloneJson(eventExample);
        if (ownerPresent) event.owner = owner;
        else delete event.owner;
        if (sequencePresent) event.ownerSequence = ownerSequence;
        else delete event.ownerSequence;
        const expected = ownerPresent && typeof owner === 'string' && owner.length > 0
          && sequencePresent && Number.isInteger(ownerSequence) && ownerSequence >= 0;
        return validateEvent(event) === expected;
      },
    ),
    { numRuns: runs, seed: 20261219 },
    'every event has a nonempty authoritative owner and a nonnegative integer owner sequence',
  );
  const statusEvent = cloneJson(eventExample);
  statusEvent.kind = 'status';
  statusEvent.payload = { state: 'idle' };
  assert.equal(validateEvent(statusEvent), true, 'status events without options must pass EventV1 schema');
  assert.deepEqual(semanticErrors(statusEvent, 'event'), [], 'status events without options must pass semantic validation');
  assertProperty(
    fc.property(fc.string({ minLength: 1, maxLength: 128 }), (state) => {
      const status = cloneJson(eventExample);
      status.kind = 'status';
      status.payload = { state };
      return validateEvent(status) && semanticErrors(status, 'event').length === 0;
    }),
    { numRuns: runs, seed: 20261218 },
    'valid status events without options pass schema and semantic validation',
  );

  const bindingFixture = readJson(path.join(examplesDir, 'bindings', 'draft-operation-choice.json'));
  const nonEmptyUniqueOptions = fc.uniqueArray(optionIdArb, { minLength: 1, maxLength: 12 }).map((ids) => (
    ids.map((id, index) => ({ id, label: `Option ${index}` }))
  ));
  const draftHashArb = fc.stringMatching(/^[a-z0-9][a-z0-9-]{0,39}$/);
  const matchingChoiceCases = nonEmptyUniqueOptions.chain((options) => {
    const selectedChoice = fc.constantFrom(...options.map((option) => option.id));
    return fc.tuple(selectedChoice, draftHashArb).map(([choice, hash]) => ({ options, choice, hash }));
  });
  assertProperty(
    fc.property(matchingChoiceCases, ({ options, choice, hash }) => {
      const pair = cloneJson(bindingFixture);
      pair.operation.sourceContext.options = options;
      pair.draft.hash = hash;
      pair.operation.draftHash = hash;
      pair.draft.choice = choice;
      pair.operation.payload.choice = choice;
      pair.operation.sourceContext.answers.choice = choice;
      return draftChoiceBindingErrors(pair.draft, pair.operation).length === 0;
    }),
    { numRuns: runs, seed: 20261221 },
    'a matching offered draft choice and hash are accepted',
  );

  const choiceBindingCases = fc.tuple(
    optionIdArb,
    optionIdArb,
    optionIdArb,
    fc.boolean(),
    fc.boolean(),
    fc.boolean(),
  );
  assertProperty(
    fc.property(
      choiceBindingCases,
      ([draftChoice, payloadChoice, answerChoice, draftPresent, payloadPresent, answerPresent]) => {
        const pair = cloneJson(bindingFixture);
        pair.draft.hash = 'reviewed-hash';
        pair.operation.draftHash = pair.draft.hash;
        if (draftPresent) pair.draft.choice = draftChoice;
        else delete pair.draft.choice;
        if (payloadPresent) pair.operation.payload.choice = payloadChoice;
        else delete pair.operation.payload.choice;
        if (answerPresent) pair.operation.sourceContext.answers.choice = answerChoice;
        else delete pair.operation.sourceContext.answers.choice;

        const allAbsent = !draftPresent && !payloadPresent && !answerPresent;
        const allPresent = draftPresent && payloadPresent && answerPresent;
        const choicesMatch = draftChoice === payloadChoice && draftChoice === answerChoice;
        const choiceMatches = allAbsent || (allPresent && choicesMatch);
        const expectedErrors = choiceMatches ? [] : [DRAFT_CHOICE_BINDING_ERROR];
        return JSON.stringify(draftChoiceBindingErrors(pair.draft, pair.operation).sort())
          === JSON.stringify(expectedErrors);
      },
    ),
    { numRuns: runs, seed: 20261220 },
    'a reviewed draft choice is absent everywhere or present and equal in all typed fields',
  );

  const draftHashMismatchCases = nonEmptyUniqueOptions.chain((options) => {
    const selectedChoice = fc.constantFrom(...options.map((option) => option.id));
    const distinctHashes = fc.uniqueArray(draftHashArb, { minLength: 2, maxLength: 2 });
    return fc.tuple(selectedChoice, distinctHashes).map(([choice, [draftHash, operationHash]]) => ({
      options,
      choice,
      draftHash,
      operationHash,
    }));
  });
  assertProperty(
    fc.property(draftHashMismatchCases, ({ options, choice, draftHash, operationHash }) => {
      const pair = cloneJson(bindingFixture);
      pair.operation.sourceContext.options = options;
      pair.draft.hash = draftHash;
      pair.operation.draftHash = operationHash;
      pair.draft.choice = choice;
      pair.operation.payload.choice = choice;
      pair.operation.sourceContext.answers.choice = choice;
      return JSON.stringify(draftChoiceBindingErrors(pair.draft, pair.operation).sort())
        === JSON.stringify([DRAFT_HASH_BINDING_ERROR]);
    }),
    { numRuns: runs, seed: 20261222 },
    'a stale operation draftHash is rejected when all offered choice fields match',
  );
  const optionPathCases = [
    {
      schemaStem: 'ask',
      expectedError: 'options contains duplicate option IDs',
      build: (options) => ({ ...cloneJson(askExample), options }),
    },
    {
      schemaStem: 'event',
      expectedError: 'payload.options contains duplicate option IDs',
      build: (options) => {
        const event = cloneJson(eventExample);
        event.payload.options = options;
        return event;
      },
    },
    {
      schemaStem: 'operation',
      expectedError: 'sourceContext.options contains duplicate option IDs',
      build: (options) => {
        const operation = cloneJson(operationExample);
        operation.sourceContext.options = options;
        operation.sourceContext.answers.choice = options[0].id;
        operation.payload.choice = options[0].id;
        return operation;
      },
    },
    {
      schemaStem: 'mailbox',
      expectedError: 'record.sourceContext.options contains duplicate option IDs',
      build: (options) => {
        const mailbox = cloneJson(mailboxExample);
        mailbox.record = cloneJson(operationExample);
        mailbox.wakeUp.operationId = mailbox.record.id;
        mailbox.acknowledgement.operationId = mailbox.record.id;
        mailbox.record.sourceContext.options = options;
        mailbox.record.sourceContext.answers.choice = options[0].id;
        mailbox.record.payload.choice = options[0].id;
        return mailbox;
      },
    },
  ];
  assertProperty(
    fc.property(duplicateLists, (options) => optionPathCases.every((testCase) => {
      const errors = semanticErrors(testCase.build(options), testCase.schemaStem);
      return errors.length === 1 && errors[0] === testCase.expectedError;
    })),
    { numRuns: runs, seed: 20261215 },
    'every contract-defined option list rejects duplicate IDs without treating opaque payload options as a choice list',
  );

  const operationChoiceCases = nonEmptyUniqueOptions.chain((options) => {
    const offeredId = fc.constantFrom(...options.map((option) => option.id));
    const unofferedId = optionIdArb.filter((id) => !options.some((option) => option.id === id));
    return fc.tuple(fc.boolean(), fc.boolean(), offeredId, unofferedId)
      .map(([answerIsOffered, payloadIsOffered, offered, unoffered]) => ({
        options,
        answerId: answerIsOffered ? offered : unoffered,
        payloadId: payloadIsOffered ? offered : unoffered,
      }));
  });
  assertProperty(
    fc.property(operationChoiceCases, ({ options, answerId, payloadId }) => {
      const operation = cloneJson(operationExample);
      operation.sourceContext.options = options;
      operation.sourceContext.answers.choice = answerId;
      operation.payload.choice = payloadId;
      const mailbox = cloneJson(mailboxExample);
      mailbox.record = cloneJson(operation);
      mailbox.wakeUp.operationId = mailbox.record.id;
      mailbox.acknowledgement.operationId = mailbox.record.id;
      const offeredIds = new Set(options.map((option) => option.id));
      const expectedErrors = (prefix) => [
        !offeredIds.has(answerId) && `${prefix}sourceContext.answers.choice must be an offered option ID`,
        !offeredIds.has(payloadId) && `${prefix}payload.choice must be an offered option ID`,
      ].filter(Boolean).sort();
      const matchesExpected = (document, schemaStem, prefix) => {
        const errors = semanticErrors(document, schemaStem).sort();
        return JSON.stringify(errors) === JSON.stringify(expectedErrors(prefix));
      };
      return matchesExpected(operation, 'operation', '')
        && matchesExpected(mailbox, 'mailbox', 'record.');
    }),
    { numRuns: runs, seed: 20261216 },
    'standalone and mailbox operations reject each unoffered literal choice field and ignore other payload properties',
  );

  const distinctMailboxIds = fc.tuple(optionIdArb, optionIdArb)
    .filter(([recordId, otherId]) => recordId !== otherId);
  const mailboxReferenceCases = distinctMailboxIds.chain(([recordId, otherId]) => (
    fc.tuple(fc.boolean(), fc.boolean(), fc.boolean(), fc.boolean())
      .map(([wakeUpPresent, wakeUpMatches, acknowledgementPresent, acknowledgementMatches]) => ({
        recordId,
        otherId,
        wakeUpPresent,
        wakeUpMatches,
        acknowledgementPresent,
        acknowledgementMatches,
      }))
  ));
  assertProperty(
    fc.property(mailboxReferenceCases, ({
      recordId,
      otherId,
      wakeUpPresent,
      wakeUpMatches,
      acknowledgementPresent,
      acknowledgementMatches,
    }) => {
      const mailbox = cloneJson(mailboxExample);
      mailbox.record.id = recordId;
      if (wakeUpPresent) {
        mailbox.wakeUp.operationId = wakeUpMatches ? recordId : otherId;
      } else {
        delete mailbox.wakeUp;
      }
      if (acknowledgementPresent) {
        mailbox.acknowledgement.operationId = acknowledgementMatches ? recordId : otherId;
      } else {
        delete mailbox.acknowledgement;
      }
      const expectedErrors = [
        wakeUpPresent && !wakeUpMatches && 'wakeUp.operationId must match record.id',
        acknowledgementPresent && !acknowledgementMatches
          && 'acknowledgement.operationId must match record.id',
      ].filter(Boolean).sort();
      return JSON.stringify(semanticErrors(mailbox, 'mailbox').sort())
        === JSON.stringify(expectedErrors);
    }),
    { numRuns: runs, seed: 20261217 },
    'present mailbox references use the durable record ID; matching and omitted references are accepted',
  );

  const syncExample = readJson(path.join(examplesDir, 'sync-message.json'));
  const syncSchema = schemas.find((schema) => schema.stem === 'sync-message');
  assert.ok(syncSchema, 'The SyncMessageV1 schema must be registered');
  const validateSyncMessage = ajv.getSchema(syncSchema.uri);
  for (const [fixture, error] of Object.entries({
    'unbound-item': 'items[0]', 'empty-events-with-item': 'items[0]',
    'wrong-item-revision': 'items[0]', 'duplicate-event-id': 'events[1].id',
  })) {
    const message = readJson(path.join(invalidDir, `sync-message-semantic-${fixture}.json`));
    assert.equal(validateSyncMessage(message), true, `${fixture} must pass schema`);
    assert.ok(semanticErrors(message, 'sync-message').some((value) => value.startsWith(error)), `${fixture} must fail its intended rule`);
  }
  // Issue 73: an empty message preserves the previously validated owner position.
  const keepAlive = cloneJson(syncExample);
  keepAlive.events = [];
  keepAlive.items = [];
  for (let previousCursor = 0; previousCursor <= 3; previousCursor += 1) {
    for (let cursor = 0; cursor <= 3; cursor += 1) {
      keepAlive.cursor = cursor;
      const errors = semanticErrors(keepAlive, 'sync-message', { previousCursor });
      assert.equal(errors.length === 0, cursor === previousCursor);
    }
  }
  keepAlive.cursor = 999;
  assert.ok(semanticErrors(keepAlive, 'sync-message', { previousCursor: 1 }).length > 0);
  assert.ok(semanticErrors(keepAlive, 'sync-message').length > 0);
  const distinctEvents = readJson(path.join(invalidDir, 'sync-message-semantic-duplicate-event-id.json'));
  distinctEvents.events[1].id = 'event-2';
  assert.deepEqual(semanticErrors(distinctEvents, 'sync-message'), [], 'Issue 73: distinct event IDs are accepted');
  const inconsistentSync = cloneJson(syncExample);
  inconsistentSync.events[0].owner = 'core-2';
  inconsistentSync.cursor = 999;
  assert.equal(validateSyncMessage(inconsistentSync), true, 'Issue 73: schema alone cannot enforce bindings');
  assert.equal(semanticErrors(inconsistentSync, 'sync-message').length, 2, 'Issue 73: implementations must reject both binding errors');
  assertProperty(
    fc.property(
      ownerArb,
      ownerSequenceArb,
      fc.boolean(),
      fc.boolean(),
      (owner, cursor, ownerPresent, cursorPresent) => {
        const message = cloneJson(syncExample);
        message.events = [];
        if (ownerPresent) message.owner = owner;
        else delete message.owner;
        if (cursorPresent) message.cursor = cursor;
        else delete message.cursor;
        const expected = ownerPresent && typeof owner === 'string' && owner.length > 0
          && cursorPresent && Number.isInteger(cursor) && cursor >= 0;
        return validateSyncMessage(message) === expected;
      },
    ),
    { numRuns: runs, seed: 20261223 },
    'every sync message has a nonempty authoritative owner and a nonnegative integer cursor',
  );

  assertProperty(fc.property(fc.constantFrom('source', 'account', 'object', 'occurrence', 'revision'), fc.boolean(), (field, matches) => {
    const message = cloneJson(syncExample);
    if (!matches && field === 'revision') message.items[0].revision += 1;
    else if (!matches) message.items[0].key[field] += '-other';
    return (semanticErrors(message, 'sync-message').length === 0) === matches;
  }), { numRuns: runs, seed: 20261225 }, 'Issue 73: each carried row matches an event identity and revision');

  const syncEventSpecArb = fc.record({
    owner: fc.constantFrom('core-1', 'core-2', 'core-3'),
    ownerSequence: fc.integer({ min: 0, max: 10 }),
  });
  assertProperty(
    fc.property(
      fc.constantFrom('core-1', 'core-2', 'core-3'),
      fc.integer({ min: 0, max: 10 }),
      fc.array(syncEventSpecArb, { maxLength: 4 }),
      (syncOwner, cursor, eventSpecs) => {
        const message = cloneJson(syncExample);
        message.owner = syncOwner;
        message.cursor = cursor;
        message.items = [];
        message.events = eventSpecs.map((spec, index) => {
          const event = cloneJson(eventExample);
          event.id = `event-${index + 1}`;
          event.owner = spec.owner;
          event.ownerSequence = spec.ownerSequence;
          return event;
        });
        const expectedErrors = [];
        let lastSequence = -1;
        eventSpecs.forEach((spec, index) => {
          if (spec.owner !== syncOwner) expectedErrors.push(`events[${index}].owner must match sync message owner`);
          if (spec.ownerSequence <= lastSequence) expectedErrors.push(`events[${index}].ownerSequence must strictly increase`);
          lastSequence = spec.ownerSequence;
        });
        if (eventSpecs.length > 0 && cursor !== lastSequence) {
          expectedErrors.push('cursor must match the last carried ownerSequence');
        }
        return JSON.stringify(semanticErrors(message, 'sync-message', { previousCursor: cursor }).sort())
          === JSON.stringify(expectedErrors.sort());
      },
    ),
    { numRuns: runs, seed: 20261224 },
    'sync messages bind owner, strictly increasing ownerSequence, and cursor to carried events',
  );
  return runs;
}

const schemaPaths = ['primitives', 'contracts']
  .flatMap((directory) => listFiles(path.join(projectRoot, directory)))
  .filter((filePath) => filePath.endsWith(schemaSuffix))
  .sort();
assert.ok(schemaPaths.length > 0, 'No version 1 schemas were found');

const ajv = new Ajv({ allErrors: true, strict: false });
require("ajv-formats")(ajv, ["date-time"]);
const schemas = schemaPaths.map((filePath) => {
  const schema = readJson(filePath);
  assert.equal(schema.$schema, 'http://json-schema.org/draft-07/schema#', `${path.basename(filePath)} must use Draft 7`);
  assert.equal(schema.properties.version.const, 1, `${path.basename(filePath)} must declare version 1`);
  assert.equal(schema.additionalProperties, false, `${path.basename(filePath)} must reject unknown root fields`);
  const uri = pathToFileURL(path.resolve(filePath)).href;
  ajv.addSchema(schema, uri);
  return {
    filePath,
    stem: path.basename(filePath, schemaSuffix),
    uri,
  };
});

for (const stem of ['ask', 'event', 'operation', 'mailbox']) {
  assert.ok(fs.existsSync(path.join(examplesDir, `${stem}.json`)), `Missing example for ${stem}`);
}
const propertyRuns = runSemanticProperties();

let exampleCount = 0;
let invalidFixtureCount = 0;
let schemaInvalidFixtureCount = 0;
const consumedInvalids = new Set();
for (const schema of schemas) {
  const validate = ajv.getSchema(schema.uri);
  assert.ok(validate, `Could not compile ${path.basename(schema.filePath)}`);

  const examplePath = path.join(examplesDir, `${schema.stem}.json`);
  assert.ok(fs.existsSync(examplePath), `Missing example for ${path.basename(schema.filePath)}`);
  const example = readJson(examplePath);
  assert.equal(validate(example), true, `${schema.stem}.json: ${JSON.stringify(validate.errors)}`);
  assert.deepEqual(semanticErrors(example, schema.stem), [], `${schema.stem}.json: semantic contract failure`);
  exampleCount += 1;

  const fixtures = fs.readdirSync(invalidDir)
    .filter((name) => name.startsWith(`${schema.stem}-`) && name.endsWith('.json'))
    .sort();
  const schemaFixtures = fixtures.filter((name) => !name.startsWith(`${schema.stem}-semantic-`));
  assert.ok(schemaFixtures.length > 0, `Missing schema rejection fixture for ${schema.stem}`);
  schemaInvalidFixtureCount += schemaFixtures.length;

  for (const fixtureName of fixtures) {
    const fixturePath = path.join(invalidDir, fixtureName);
    const fixture = readJson(fixturePath);
    consumedInvalids.add(fixtureName);
    if (fixtureName.startsWith(`${schema.stem}-semantic-`)) {
      assert.equal(validate(fixture), true, `${fixtureName} must pass its JSON Schema before semantic checks`);
      assert.notDeepEqual(semanticErrors(fixture, schema.stem), [], `${fixtureName} must violate a semantic rule`);
    } else {
      assert.equal(validate(fixture), false, `${fixtureName} must fail its JSON Schema`);
      assert.notEqual(validate.errors, null, `${fixtureName} should report a schema error`);
    }
    invalidFixtureCount += 1;
  }
}

const storageScenarios = listFiles(path.join(projectRoot, 'contracts', 'storage-scenarios'))
  .filter((filePath) => filePath.endsWith('.json')).sort();
assert.ok(storageScenarios.length > 0, 'Storage scenarios must not be empty');
const validateStorageScenario = ajv.getSchema(schemas.find((schema) => schema.stem === 'storage-scenario').uri);
const scenarioExample = readJson(path.join(examplesDir, 'storage-scenario.json'));
// Scenario outcomes use the refusal vocabulary in contracts/README.md.
for (const outcome of ['stale', 'already answered', 'owner offline', 'contested', 'queued offline',
  'unknown', 'expired', 'superseded', 'refused', 'ok']) {
  const scenario = cloneJson(scenarioExample);
  scenario.steps[0].expected = { outcome };
  assert.equal(validateStorageScenario(scenario), true, `Scenario outcome ${outcome} must be accepted`);
}
for (const outcome of ['success', 'already-answered', '', null]) {
  const scenario = cloneJson(scenarioExample);
  scenario.steps[0].expected = { outcome };
  assert.equal(validateStorageScenario(scenario), false, `Scenario outcome ${outcome} must be rejected`);
}
for (const filePath of storageScenarios) {
  assert.equal(validateStorageScenario(readJson(filePath)), true,
    `${path.basename(filePath)}: ${JSON.stringify(validateStorageScenario.errors)}`);
}
console.log(`Validated ${storageScenarios.length} storage scenarios against their schema; storage behavior is not executed.`);

assert.equal(schemaInvalidFixtureCount >= schemas.length, true, 'Each schema needs a schema-invalid fixture');
const allInvalidFiles = fs.readdirSync(invalidDir).filter((name) => name.endsWith('.json'));
assert.deepEqual([...allInvalidFiles].sort(), [...consumedInvalids].sort(), 'Every rejection fixture must match a schema');

require('./check-draft.cjs');
require('./check-operation.cjs');
console.log(`Validated ${schemas.length} schemas, ${exampleCount} examples and ${invalidFixtureCount} rejection fixtures.`);
console.log(`Choice, journal ownership, mailbox and sync semantics passed ${propertyRuns} generated cases in each of fifteen seeded property runs.`);
