import { execFileSync, spawn } from 'node:child_process';
import { existsSync, mkdtempSync, renameSync, rmSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const DISCLAIM_SRC = fileURLToPath(new URL('./disclaim_spawn.c', import.meta.url));

export function makeTempDir(prefix) {
  return mkdtempSync(join(tmpdir(), prefix));
}

export function removeDirSafe(dir) {
  if (!dir) return;
  try {
    rmSync(dir, { recursive: true, force: true });
  } catch {}
}

function ensureDisclaimHelper() {
  const binPath = join(tmpdir(), 'scd-soak-disclaim-spawn');
  const srcMtime = statSync(DISCLAIM_SRC).mtimeMs;
  if (existsSync(binPath)) {
    try {
      if (statSync(binPath).mtimeMs >= srcMtime) return binPath;
    } catch {}
  }
  const tmpOut = join(tmpdir(), `scd-soak-disclaim-spawn-${process.pid}-${Date.now()}`);
  execFileSync('clang', ['-O2', DISCLAIM_SRC, '-o', tmpOut], { stdio: 'pipe' });
  renameSync(tmpOut, binPath);
  return binPath;
}

export function detectBrave(explicit) {
  if (explicit) return explicit;
  const candidates =
    process.platform === 'darwin'
      ? [
          '/Applications/Brave Browser.app/Contents/MacOS/Brave Browser',
          '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
        ]
      : process.platform === 'win32'
        ? [
            'C:\\Program Files\\BraveSoftware\\Brave-Browser\\Application\\brave.exe',
            'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe',
          ]
        : [
            '/usr/bin/brave-browser',
            '/usr/bin/chromium',
            '/usr/bin/chromium-browser',
            '/usr/bin/google-chrome',
          ];
  for (const path of candidates) {
    if (existsSync(path)) return path;
  }
  throw new Error('Browser binary not found; pass --brave <path>');
}

export function waitForLine(child, streamName, regex, timeoutMs = 45000) {
  return new Promise((resolve, reject) => {
    let buffer = '';
    let settled = false;
    const stream = child[streamName];

    const done = (err, match) => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      stream?.off('data', onData);
      child.off('exit', onExit);
      if (err) reject(err);
      else resolve(match);
    };

    const onData = (chunk) => {
      buffer += chunk.toString('utf8');
      const lines = buffer.split(/\r?\n/);
      buffer = lines.pop() ?? '';
      for (const line of lines) {
        const m = line.match(regex);
        if (m) {
          done(null, m);
          return;
        }
      }
      const tailMatch = buffer.match(regex);
      if (tailMatch) done(null, tailMatch);
    };

    const onExit = (code, signal) => {
      done(new Error(`Process exited before matching ${regex} (code=${code}, signal=${signal})`));
    };

    const timer = setTimeout(() => {
      done(new Error(`Timeout waiting for ${regex} on ${streamName}`));
    }, timeoutMs);

    stream?.on('data', onData);
    child.on('exit', onExit);
  });
}

export async function spawnHostProcess(binPath, args, env, urlTimeoutMs = 60000) {
  const useDisclaim = process.platform === 'darwin';
  const cmd = useDisclaim ? ensureDisclaimHelper() : binPath;
  const cmdArgs = useDisclaim ? [binPath, ...args] : args;

  const child = spawn(cmd, cmdArgs, {
    env: { ...process.env, ...env },
    stdio: ['ignore', 'pipe', 'pipe'],
  });
  let stderrTail = '';
  child.stderr?.on('data', (chunk) => {
    stderrTail = (stderrTail + chunk.toString('utf8')).slice(-4000);
  });
  try {
    const pidPromise = useDisclaim
      ? waitForLine(child, 'stderr', /SOAK_HOST_PID=(\d+)/, 15000).then((m) => Number(m[1]))
      : Promise.resolve(child.pid);
    const urlPromise = waitForLine(
      child,
      'stdout',
      /(?:MAIN:\s*)?(https?:\/\/127\.0\.0\.1:\d+\/#t=\S+)/,
      urlTimeoutMs,
    );
    const [hostPid, match] = await Promise.all([pidPromise, urlPromise]);
    child.hostPid = hostPid;
    return {
      child,
      pid: hostPid,
      url: match[1],
      port: Number(new URL(match[1]).port),
      binName: basename(binPath),
      stderrTail: () => stderrTail,
    };
  } catch (err) {
    killChild(child);
    throw new Error(`${err.message}\nstderr:\n${stderrTail}`);
  }
}

export async function spawnHeadlessBrave(opts) {
  const { bravePath, profileDir, durationSec, useGpu } = opts;
  const braveArgs = [
    '--headless=new',
    '--use-mock-keychain',
    '--no-first-run',
    '--no-default-browser-check',
    '--disable-background-timer-throttling',
    '--disable-backgrounding-occluded-windows',
    '--disable-renderer-backgrounding',
    '--window-size=1280,800',
    '--remote-debugging-port=0',
    `--user-data-dir=${profileDir}`,
    'about:blank',
  ];
  if (!useGpu) braveArgs.splice(7, 0, '--disable-gpu');
  if (process.platform === 'linux' && typeof process.getuid === 'function' && process.getuid() === 0) {
    braveArgs.splice(1, 0, '--no-sandbox', '--disable-dev-shm-usage');
  }

  const alarmSec = Math.ceil(durationSec + 600);
  const usePerlAlarm = process.platform !== 'win32';
  const cmd = usePerlAlarm ? 'perl' : bravePath;
  const args = usePerlAlarm
    ? ['-e', `alarm ${alarmSec}; exec @ARGV`, '--', bravePath, ...braveArgs]
    : braveArgs;

  const child = spawn(cmd, args, {
    stdio: ['ignore', 'pipe', 'pipe'],
  });
  let stderrTail = '';
  child.stderr?.on('data', (chunk) => {
    stderrTail = (stderrTail + chunk.toString('utf8')).slice(-4000);
  });
  try {
    const match = await waitForLine(
      child,
      'stderr',
      /DevTools listening on (ws:\/\/127\.0\.0\.1:(\d+)\/\S+)/,
      30000,
    );
    return {
      child,
      browserWsUrl: match[1],
      debugPort: Number(match[2]),
      stderrTail: () => stderrTail,
    };
  } catch (err) {
    killChild(child);
    throw new Error(`${err.message}\nBrave stderr:\n${stderrTail}`);
  }
}

function sendSignalSafe(pid, sig) {
  if (!pid || pid <= 0) return;
  try {
    process.kill(pid, sig);
  } catch {}
}

export function killChild(child) {
  if (!child) return;
  const hostPid = child.hostPid;
  if (hostPid && hostPid !== child.pid) sendSignalSafe(hostPid, 'SIGTERM');
  if (child.exitCode === null && !child.killed) {
    try {
      child.kill('SIGTERM');
    } catch {}
  }
  setTimeout(() => {
    if (hostPid && hostPid !== child.pid) sendSignalSafe(hostPid, 'SIGKILL');
    if (child.exitCode === null) {
      try {
        child.kill('SIGKILL');
      } catch {}
    }
  }, 4000).unref();
}
