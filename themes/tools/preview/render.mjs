import { execFileSync, spawn } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, delimiter, join, resolve } from 'node:path';
import { parseArgs } from 'node:util';
import { git } from '../git.mjs';
import { print } from '../summary.mjs';
import { launchChrome } from './chrome.mjs';

const WIDTH = 1280;
const HEIGHT = 800;
const QUALITIES = [80, 70, 60, 50];
const READY_TIMEOUT_MS = 60_000;
const SETTLE_MS = 2500;
const USER_AGENT =
  'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36';

const READY = `(() => {
  const images = [...document.querySelectorAll('[data-ui="main"] img, [data-ui="player"] img')].filter((img) => {
    const box = img.getBoundingClientRect();
    return box.bottom > 0 && box.top < innerHeight && box.right > 0 && box.left < innerWidth;
  });
  return document.fonts.status === 'loaded' && images.length > 1 && images.every((img) => img.complete);
})()`;
const SCROLL = `document.querySelector('[data-ui="main"]')?.scrollTo({ top: 240, behavior: 'instant' })`;
const STATE = `({ fonts: document.fonts.status, images: document.querySelectorAll('[data-ui="main"] img').length, text: document.body.innerText.slice(0, 120) })`;
const FINISH = `(async () => {
  for (const animation of document.getAnimations()) {
    if (animation.playState !== 'finished') continue;
    try {
      animation.commitStyles();
      animation.cancel();
    } catch {}
  }
  await document.fonts.ready;
})()`;

const { values, positionals } = parseArgs({
  options: {
    dist: { type: 'string' },
    chrome: { type: 'string' },
    out: { type: 'string' },
    since: { type: 'string' },
    'preview-bin': { type: 'string' },
    count: { type: 'boolean', default: false },
    verbose: { type: 'boolean', default: false },
  },
  allowPositionals: true,
});

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
const root = resolve(import.meta.dirname, '..', '..', '..');

function listThemeIds() {
  return readdirSync(join(root, 'themes'), { withFileTypes: true })
    .filter((item) => item.isDirectory() && item.name !== 'tools')
    .map((item) => item.name)
    .sort();
}

const changed = values.since
  ? new Set(
      git(root, ['diff', '--name-only', `${values.since}...HEAD`, '--', 'themes'])
        .split('\n')
        .map((path) => path.split('/')[1]),
    )
  : null;
const dirs =
  positionals.length > 0
    ? positionals.map((dir) => resolve(dir))
    : listThemeIds()
        .filter((id) => !changed || changed.has(id))
        .map((id) => join(root, 'themes', id));

if (values.count) {
  console.log(dirs.length);
  process.exit(0);
}

const distDir = resolve(values.dist ?? join(root, 'ui', 'dist'));
if (!existsSync(join(distDir, 'index.html'))) {
  console.error(`missing UI bundle at ${distDir}; build ui/ first (pnpm --dir ui build)`);
  process.exit(1);
}

const { inspectThemeCss, THEME_LIMITS } = await import('../validator.mjs');

const validDirs = [];
let failed = 0;
for (const dir of dirs) {
  const id = basename(dir);
  try {
    const assetsDir = join(dir, 'assets');
    const assets = existsSync(assetsDir) ? readdirSync(assetsDir) : [];
    const source = readFileSync(join(dir, 'theme.css'), 'utf8');
    const report = inspectThemeCss(source, assets);
    if (report.errors.length > 0) {
      const first = report.errors[0];
      throw new Error(`theme.css:${first.line}:${first.column} ${first.code} ${first.message}`);
    }
    validDirs.push(dir);
  } catch (error) {
    failed++;
    print(`${id}: ${error.message}`);
  }
}

if (validDirs.length === 0) {
  process.exit(failed > 0 ? 1 : 0);
}

function resolvePreviewBin() {
  const explicit = values['preview-bin'] ?? process.env.SCD_PREVIEW_BIN;
  if (explicit && existsSync(explicit)) return resolve(explicit);
  const name = process.platform === 'win32' ? 'preview.exe' : 'preview';
  const targetDir = process.env.CARGO_TARGET_DIR
    ? resolve(process.env.CARGO_TARGET_DIR)
    : join(root, 'target');
  for (const profile of ['debug', 'release']) {
    const candidate = join(targetDir, profile, 'examples', name);
    if (existsSync(candidate)) return candidate;
  }
  execFileSync('cargo', ['build', '-p', 'scd-host', '--example', 'preview', '--locked'], {
    cwd: root,
    stdio: ['ignore', 'ignore', 'inherit'],
  });
  return join(targetDir, 'debug', 'examples', name);
}

async function startPreviewHost(extraDirs) {
  const bin = resolvePreviewBin();
  const env = { ...process.env, SCD_PREVIEW_LANG: 'en' };
  if (extraDirs.length > 0) {
    env.SCD_PREVIEW_THEME_DIRS = extraDirs.join(delimiter);
  }
  const child = spawn(bin, [], {
    cwd: root,
    env,
    stdio: ['ignore', 'pipe', 'pipe'],
  });
  let stderr = '';
  child.stderr.on('data', (chunk) => {
    stderr += chunk;
    if (values.verbose) process.stderr.write(chunk);
  });
  const mainUrl = await new Promise((resolveUrl, reject) => {
    let stdout = '';
    const timer = setTimeout(() => {
      reject(new Error(`preview host timed out\n${stderr}`));
    }, READY_TIMEOUT_MS);
    child.stdout.on('data', (chunk) => {
      stdout += chunk;
      const match = /^MAIN:\s+(http:\/\/127\.0\.0\.1:\d+\/#t=\S+)$/m.exec(stdout);
      if (match) {
        clearTimeout(timer);
        resolveUrl(match[1]);
      }
    });
    child.on('exit', (code) => {
      clearTimeout(timer);
      reject(new Error(`preview host exited with ${code}\n${stderr}`));
    });
  });
  const stop = async () => {
    const exited = new Promise((done) => child.once('exit', done));
    child.kill('SIGTERM');
    await Promise.race([exited, sleep(3000)]);
    if (child.exitCode === null) child.kill('SIGKILL');
  };
  return { mainUrl, stop };
}

async function evaluate(browser, sessionId, expression) {
  const result = await browser.send(
    'Runtime.evaluate',
    { expression, awaitPromise: true, returnByValue: true },
    sessionId,
  );
  if (result.exceptionDetails) throw new Error(result.exceptionDetails.text);
  return result.result.value;
}

const themesDir = join(root, 'themes');
const extraDirs = validDirs.filter((dir) => resolve(dir, '..') !== themesDir);
const host = await startPreviewHost(extraDirs);
const hostOrigin = new URL(host.mainUrl).origin;
const hostPort = new URL(host.mainUrl).port;

const playwright = existsSync('/ms-playwright')
  ? readdirSync('/ms-playwright').find((name) => /^chromium-\d+$/.test(name))
  : undefined;
const browser = await launchChrome(
  values.chrome ??
    process.env.CHROME_BIN ??
    (playwright ? `/ms-playwright/${playwright}/chrome-linux/chrome` : 'google-chrome'),
);

try {
  const { targetId } = await browser.send('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.send('Target.attachToTarget', { targetId, flatten: true });
  browser.listeners.add((message) => {
    if (message.sessionId !== sessionId || message.method !== 'Fetch.requestPaused') return;
    const { requestId, request } = message.params;
    const url = new URL(request.url);
    const local =
      url.protocol === 'data:' ||
      url.protocol === 'blob:' ||
      (url.protocol === 'http:' && url.hostname === '127.0.0.1' && url.port === hostPort);
    const method = local ? 'Fetch.continueRequest' : 'Fetch.failRequest';
    const params = local ? { requestId } : { requestId, errorReason: 'BlockedByClient' };
    browser.send(method, params, sessionId).catch(() => {});
  });
  await browser.send('Fetch.enable', { patterns: [{ urlPattern: '*' }] }, sessionId);
  await browser.send(
    'Emulation.setDeviceMetricsOverride',
    { width: WIDTH, height: HEIGHT, deviceScaleFactor: 1, mobile: false },
    sessionId,
  );
  await browser.send(
    'Emulation.setUserAgentOverride',
    { userAgent: USER_AGENT, platform: 'Linux x86_64' },
    sessionId,
  );
  await browser.send('Page.enable', {}, sessionId);
  await browser.send('Page.navigate', { url: host.mainUrl }, sessionId);

  const waitReady = async () => {
    const deadline = Date.now() + READY_TIMEOUT_MS;
    while (!(await evaluate(browser, sessionId, READY).catch(() => false))) {
      if (Date.now() > deadline) {
        const state = await evaluate(browser, sessionId, STATE);
        throw new Error(`the app did not render the home page: ${JSON.stringify(state)}`);
      }
      await sleep(250);
    }
  };

  await waitReady();
  await evaluate(
    browser,
    sessionId,
    `(() => {
      const style = document.createElement('style');
      style.textContent = '[data-sonner-toaster] { display: none !important; }';
      document.head.appendChild(style);
    })()`,
  );

  for (const dir of validDirs) {
    const id = basename(dir);
    try {
      const applyExpr = `(async () => {
        const post = async (method, body) => {
          const res = await fetch(${JSON.stringify(hostOrigin)} + '/rpc/' + method, {
            method: 'POST',
            headers: { 'content-type': 'application/json' },
            body: JSON.stringify(body),
          });
          if (!res.ok) throw new Error(method + ': HTTP ' + res.status);
        };
        await post('themes.install', { id: ${JSON.stringify(id)} });
        await post('themes.activate', { id: ${JSON.stringify(id)} });
      })()`;
      await evaluate(browser, sessionId, applyExpr);
      await waitReady();
      await evaluate(browser, sessionId, SCROLL);
      await waitReady();
      await sleep(SETTLE_MS);
      await evaluate(browser, sessionId, FINISH);

      let bytes = null;
      for (const quality of QUALITIES) {
        const shot = await browser.send(
          'Page.captureScreenshot',
          { format: 'webp', quality, captureBeyondViewport: false },
          sessionId,
        );
        bytes = Buffer.from(shot.data, 'base64');
        if (bytes.length <= THEME_LIMITS.previewBytes) break;
      }
      if (bytes.length > THEME_LIMITS.previewBytes) throw new Error('preview stays over 256 KiB');

      const folder = values.out ? join(resolve(values.out), id) : dir;
      mkdirSync(folder, { recursive: true });
      const target = join(folder, 'preview.webp');
      writeFileSync(target, bytes);
      print(`${id}: ${target} ${(bytes.length / 1024).toFixed(1)} KiB`);
    } catch (error) {
      failed++;
      print(`${id}: ${error.message}`);
    }
  }
  await browser.send('Target.closeTarget', { targetId }).catch(() => {});
} finally {
  await browser.close();
  await host.stop();
}
process.exit(failed > 0 ? 1 : 0);
