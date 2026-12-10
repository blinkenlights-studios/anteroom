const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const Ajv = require('ajv');
const fc = require('fast-check');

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

function hasUniqueOptionIds(options) {
  const seen = new Set();
  for (const option of options) {
    if (seen.has(option.id)) return false;
    seen.add(option.id);
  }
  return true;
}

function answerIsOffered(options, answerId) {
  return options.some((option) => option.id === answerId);
}

function idsArePairwiseDistinct(options) {
  return options.every((option, index) => (
    options.slice(index + 1).every((later) => later.id !== option.id)
  ));
}

function semanticErrors(record) {
  const errors = [];

  function visit(value, location) {
    if (!value || typeof value !== 'object') return;
    if (Array.isArray(value)) {
      value.forEach((child, index) => visit(child, `${location}[${index}]`));
      return;
    }

    for (const [key, child] of Object.entries(value)) {
      const childPath = location ? `${location}.${key}` : key;
      if (key === 'options') {
        if (!Array.isArray(child) || !child.every((option) => (
          option && typeof option === 'object' && !Array.isArray(option) && typeof option.id === 'string'
        ))) {
          errors.push(`${childPath} must contain option objects with IDs`);
        } else if (!hasUniqueOptionIds(child)) {
          errors.push(`${childPath} contains duplicate option IDs`);
        }
      }
      visit(child, childPath);
    }
  }

  visit(record, '');
  if (record && record.sourceContext) {
    const { options, answers } = record.sourceContext;
    if (!Array.isArray(options)) {
      errors.push('sourceContext.options is required for a source operation');
    } else if (answers && Object.hasOwn(answers, 'choice') && !answerIsOffered(options, answers.choice)) {
      errors.push('sourceContext.answers.choice must be an offered option ID');
    }
    if (record.payload && Object.hasOwn(record.payload, 'choice')
      && Array.isArray(options) && !answerIsOffered(options, record.payload.choice)) {
      errors.push('payload.choice must be an offered option ID');
    }
  }

  return errors;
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
  return runs;
}

const schemaPaths = ['primitives', 'contracts']
  .flatMap((directory) => listFiles(path.join(projectRoot, directory)))
  .filter((filePath) => filePath.endsWith(schemaSuffix))
  .sort();
assert.ok(schemaPaths.length > 0, 'No version 1 schemas were found');

const ajv = new Ajv({ allErrors: true, strict: false });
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
  assert.deepEqual(semanticErrors(example), [], `${schema.stem}.json: semantic contract failure`);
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
      assert.notDeepEqual(semanticErrors(fixture), [], `${fixtureName} must violate a semantic rule`);
    } else {
      assert.equal(validate(fixture), false, `${fixtureName} must fail its JSON Schema`);
      assert.notEqual(validate.errors, null, `${fixtureName} should report a schema error`);
    }
    invalidFixtureCount += 1;
  }
}

assert.equal(schemaInvalidFixtureCount >= schemas.length, true, 'Each schema needs a schema-invalid fixture');
const allInvalidFiles = fs.readdirSync(invalidDir).filter((name) => name.endsWith('.json'));
assert.deepEqual([...allInvalidFiles].sort(), [...consumedInvalids].sort(), 'Every rejection fixture must match a schema');

require('./check-draft.cjs');
require('./check-operation.cjs');
const propertyRuns = runSemanticProperties();
console.log(`Validated ${schemas.length} schemas, ${exampleCount} examples and ${invalidFixtureCount} rejection fixtures.`);
console.log(`Choice semantics passed ${propertyRuns} generated cases in each of four seeded property runs.`);
