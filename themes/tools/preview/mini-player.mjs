import { execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { join, resolve } from 'node:path';

const WORKSPACE_ROOT = resolve(import.meta.dirname, '..', '..', '..');
const BIN_NAME =
  process.platform === 'win32' ? 'scd-miniplayer-preview.exe' : 'scd-miniplayer-preview';

function resolveBin() {
  const targetDir = process.env.CARGO_TARGET_DIR
    ? resolve(process.env.CARGO_TARGET_DIR)
    : join(WORKSPACE_ROOT, 'target');
  for (const profile of ['debug', 'release']) {
    const candidate = join(targetDir, profile, BIN_NAME);
    if (existsSync(candidate)) return candidate;
  }
  execFileSync(
    'cargo',
    ['build', '-p', 'scd-miniplayer', '--bin', 'scd-miniplayer-preview', '--locked'],
    { cwd: WORKSPACE_ROOT, stdio: 'inherit' },
  );
  return join(targetDir, 'debug', BIN_NAME);
}

const args = process.argv.slice(2);
const forwarded = args.length > 0 ? args : ['--all', join(WORKSPACE_ROOT, 'themes')];
execFileSync(resolveBin(), forwarded, { cwd: WORKSPACE_ROOT, stdio: 'inherit' });
