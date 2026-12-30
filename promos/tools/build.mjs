import { mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { listCampaignDirs, loadCampaign } from './validate.mjs';

function parseArgs(argv) {
  const args = { rev: 'local', out: null };
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === '--rev') args.rev = argv[++i] ?? 'local';
    else if (argv[i] === '--out') args.out = argv[++i] ?? null;
  }
  return args;
}

export function buildIndex(root, rev) {
  const dirs = listCampaignDirs(root);
  const campaigns = [];
  const errors = [];
  for (const dir of dirs) {
    const res = loadCampaign(dir);
    if (res.errors.length > 0) {
      errors.push(...res.errors);
      continue;
    }
    campaigns.push(res.campaign);
  }
  if (errors.length > 0) {
    throw new Error(errors.join('\n'));
  }
  campaigns.sort((a, b) => b.priority - a.priority || a.id.localeCompare(b.id));
  return {
    version: 1,
    rev,
    updated_at: new Date().toISOString().replace(/\.\d{3}Z$/, 'Z'),
    campaigns,
  };
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const args = parseArgs(process.argv.slice(2));
  if (!args.out) {
    console.error('Usage: node promos/tools/build.mjs --rev <sha> --out <dir>');
    process.exit(2);
  }
  const root = resolve(fileURLToPath(new URL('../..', import.meta.url)));
  const index = buildIndex(root, args.rev);
  const outDir = join(args.out, 'v1');
  mkdirSync(outDir, { recursive: true });
  writeFileSync(join(outDir, 'index.json'), `${JSON.stringify(index, null, 2)}\n`, 'utf8');
  console.log(`Built promos v1/index.json (${index.campaigns.length} campaign(s))`);
}
