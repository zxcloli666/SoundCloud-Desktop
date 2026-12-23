import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const PREFIXED = /-webkit-backdrop-filter\s*:/;
const root = fileURLToPath(new URL('../src', import.meta.url));

const offenders = readdirSync(root, { recursive: true })
  .filter((file) => file.endsWith('.css'))
  .filter((file) => PREFIXED.test(readFileSync(join(root, file), 'utf8')));

if (offenders.length > 0) {
  console.error('Write only backdrop-filter; the build adds -webkit-backdrop-filter itself.');
  console.error('A -webkit- copy after it makes the build drop the standard property:');
  for (const file of offenders) console.error(`  src/${file}`);
  process.exit(1);
}
