// Local codec for the offline tracer. Keep schema and semantic checks in one place.
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { createHash } = require('node:crypto');
const { semanticErrors } = require('../../primitives/semantic-rules.cjs');
const Ajv = require('ajv');
const ajv = new Ajv({ strict: false });
require('ajv-formats')(ajv, ['date-time']);
const schemas = new Map();
for (const dir of ['contracts', 'primitives']) {
  const base = path.resolve(__dirname, '../..', dir);
  for (const name of fs.readdirSync(base).filter(n => n.endsWith('.v1.schema.json'))) {
    const file = path.join(base, name);
    const uri = pathToFileURL(file).href;
    ajv.addSchema(require(file), uri);
    schemas.set(name.split('.')[0], uri);
  }
}

// Lengths count bytes, so arbitrary UTF-8 strings and line breaks stay unambiguous.
function emit(v, depth = 0) {
  if (depth > 64) throw Error();
  if (v === null) return 'n';
  if (typeof v === 'boolean') return v ? 't' : 'f';
  if (typeof v === 'string') return 's' + Buffer.byteLength(v) + ':' + v;
  if (typeof v === 'number' && Number.isSafeInteger(v)) return 'i' + v + ':';
  if (Array.isArray(v)) return 'a' + v.length + ':' + v.map(x => emit(x, depth + 1)).join('');
  if (typeof v !== 'object') throw Error();
  return 'o' + Object.keys(v).length + ':' +
    Object.entries(v).map(([k, x]) => emit(k) + emit(x, depth + 1)).join('');
}

process.stdout.on('error', err => {
  if (err.code === 'EPIPE') process.exit(0);
  throw err;
});

const validDate = ajv.compile({ type: 'string', format: 'date-time' });
require('node:readline').createInterface({ input: process.stdin }).on('line', line => {
  try {
    const [op, cursor, raw] = JSON.parse(line);
    const v = JSON.parse(raw);
    let result = v;
    if (op === 'hash') result = createHash('sha256').update(raw).digest('hex');
    else if (op === 'timestamp') {
      if (typeof v !== 'string' || !validDate(v)) throw Error();
      result = Date.parse(v);
    } else if (op !== 'parse') {
      if (!schemas.has(op) || !ajv.validate(schemas.get(op), v) ||
          semanticErrors(v, op, { previousCursor: cursor }).length) throw Error();
      result = true;
    }
    process.stdout.write(emit(result));
  } catch {
    process.stdout.write('!');
  }
});
