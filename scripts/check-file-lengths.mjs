// Every source and test file is at most 250 lines.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';

const LIMIT = 250;
const long = [];
function walk(dir) {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) walk(path);
    else if (/\.(ts|mjs|rs)$/.test(name)) {
      const lines = readFileSync(path, 'utf8').split('\n').length;
      if (lines > LIMIT) long.push(`${path}: ${lines} lines`);
    }
  }
}
for (const dir of ['src', 'test', 'scripts', 'publish/src', 'publish/tests']) walk(dir);
if (long.length > 0) {
  console.error(`over ${LIMIT} lines:\n${long.join('\n')}`);
  process.exit(1);
}
