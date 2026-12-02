import { join } from 'node:path';
import { parseArgs } from 'node:util';
import { previousIndex, repoRoot, tryGit } from './git.mjs';
import { listItems, loadItem, readRevoked } from './item.mjs';
import { NEWS_LIMITS } from './rules.mjs';
import { kib, print, table, writeSummary } from './summary.mjs';

const { values, positionals } = parseArgs({
  options: { previous: { type: 'string' } },
  allowPositionals: true,
});

const root = repoRoot();
const buildRev = tryGit(root, ['rev-parse', 'HEAD']);
let previous;
try {
  previous = previousIndex(root, values.previous);
} catch (error) {
  print(`error: previous index: ${error.message}`);
  process.exit(1);
}
const before = new Map((previous?.items ?? []).map((item) => [item.id, item]));
const present = listItems(root);
const ids =
  positionals.length > 0 ? positionals : [...new Set([...present, ...before.keys()])].sort();

const rows = [];
const entries = [];
let failures = 0;

const revoked = readRevoked(root);
if (!revoked) {
  failures++;
  print('error: news/revoked.json must be a list of {id, hash, reason}');
  rows.push([
    'revoked.json',
    '-',
    'invalid',
    '-',
    ['must be a list of {id, hash, reason}'],
    [],
  ]);
}

for (const id of ids) {
  const old = before.get(id);
  if (!present.includes(id)) {
    if (old) {
      print(`warning: news/${id}: removed`);
      rows.push([id, old.kind, 'removed', '-', [], ['removed']]);
    } else {
      failures++;
      print(`error: news/${id}: no such item`);
      rows.push([id, '-', '-', '-', ['no such item'], []]);
    }
    continue;
  }
  const { entry, errors, warnings } = loadItem(join(root, 'news', id), buildRev);
  let change = 'failed';
  if (entry) {
    entries.push(entry);
    if (!old) change = 'new';
    else if (old.hash !== entry.hash) change = 'updated';
    else change = 'same';
  }
  for (const line of errors) print(`error: ${line}`);
  for (const line of warnings) print(`warning: ${line}`);
  if (errors.length > 0) failures++;
  const mediaBytes = entry ? entry.media.reduce((sum, item) => sum + item.size, 0) : 0;
  rows.push([
    id,
    entry?.kind ?? '-',
    change,
    entry ? (entry.media.length > 0 ? `${entry.media.length} (${kib(mediaBytes)})` : '-') : '-',
    errors,
    warnings,
  ]);
}

if (positionals.length === 0 && failures === 0 && revoked) {
  const isRevoked = (id, hash) =>
    revoked.some((item) => item.id === id && (item.hash === '*' || item.hash === hash));
  const index = {
    schema: 1,
    generated: '1970-01-01T00:00:00Z',
    rev: buildRev ?? '0'.repeat(40),
    items: entries.filter((item) => !isRevoked(item.id, item.hash)),
    revoked: revoked.map(({ id, hash }) => ({ id, hash })),
  };
  const bytes = Buffer.byteLength(JSON.stringify(index));
  if (bytes > NEWS_LIMITS.indexBytes) {
    failures++;
    print(`error: compiled index.json (${bytes} B) is bigger than 1 MiB`);
    rows.push(['index.json', '-', 'oversized', '-', ['bigger than 1 MiB'], []]);
  }
}

const head = ['Item', 'Kind', 'Change', 'Media', 'Errors', 'Warnings'];
writeSummary(`### News check\n\n${table(head, rows)}`);
console.log(`${ids.length} checked, ${failures} with errors`);
process.exit(failures > 0 ? 1 : 0);
