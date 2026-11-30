// Every source and test file is at most 250 lines.
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const LIMIT = 250;
const long = [];
for (const dir of ['src', 'test', 'scripts']) {
  for (const name of readdirSync(dir)) {
    const lines = readFileSync(join(dir, name), 'utf8').split('\n').length;
    if (lines > LIMIT) long.push(`${dir}/${name}: ${lines} lines`);
  }
}
if (long.length > 0) {
  console.error(`over ${LIMIT} lines:\n${long.join('\n')}`);
  process.exit(1);
}
