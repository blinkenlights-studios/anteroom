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
  flow[1].message.payload.operationId = id;
  if (id === flow[0].message.id) check(flow, flows.delivery);
  else assert.throws(() => check(flow, flows.delivery));
}), { seed: 20261213, numRuns: 1000 });
fc.assert(fc.property(fc.oneof(fc.constantFrom('blue', 'green'), fc.stringMatching(/^[a-z0-9]{1,12}$/)), (choice) => {
  const flow = read('intake');
  flow[4].message.payload.choice = choice;
  flow[4].message.sourceContext.answers.choice = choice;
  if (choice === 'blue' || choice === 'green') check(flow, flows.intake);
  else assert.throws(() => check(flow, flows.intake));
}), { seed: 20261214, numRuns: 1000 });
console.log('Flow identity, choice and cursor properties passed 1000 cases each.');
