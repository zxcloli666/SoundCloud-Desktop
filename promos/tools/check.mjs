import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { listCampaignDirs, loadCampaign } from './validate.mjs';

const root = resolve(fileURLToPath(new URL('../..', import.meta.url)));
const dirs = listCampaignDirs(root);
const seenIds = new Set();
let failed = 0;

for (const dir of dirs) {
  const { campaign, errors } = loadCampaign(dir);
  if (errors.length > 0) {
    failed++;
    for (const err of errors) console.error(`ERROR: ${err}`);
    continue;
  }
  if (seenIds.has(campaign.id)) {
    failed++;
    console.error(`ERROR: duplicate campaign id "${campaign.id}"`);
    continue;
  }
  seenIds.add(campaign.id);
}

console.log(`${dirs.length} promo campaign(s) checked, ${failed} with errors`);
if (failed > 0) process.exit(1);
