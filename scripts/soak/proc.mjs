import { execFile, spawn } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';

const execFileAsync = promisify(execFile);
const MACOS_HELPER = fileURLToPath(new URL('./macos_mem.py', import.meta.url));

async function runCmd(cmd, args, maxBuffer = 16 * 1024 * 1024) {
  try {
    const { stdout } = await execFileAsync(cmd, args, { maxBuffer, timeout: 15000 });
    return stdout;
  } catch (err) {
    if (typeof err?.stdout === 'string' && err.stdout.length > 0) return err.stdout;
    return '';
  }
}

function runPythonJson(scriptPath, payload) {
  return new Promise((resolve, reject) => {
    const child = spawn('python3', [scriptPath], { stdio: ['pipe', 'pipe', 'pipe'] });
    let stdout = '';
    let stderr = '';
    const timer = setTimeout(() => {
      try { child.kill('SIGKILL'); } catch {}
      reject(new Error('macos_mem.py timeout'));
    }, 15000);
    child.stdout.on('data', (c) => { stdout += c.toString('utf8'); });
    child.stderr.on('data', (c) => { stderr += c.toString('utf8'); });
    child.on('error', (err) => { clearTimeout(timer); reject(err); });
    child.on('close', (code) => {
      clearTimeout(timer);
      if (code !== 0) return reject(new Error(`macos_mem.py exited ${code}: ${stderr}`));
      try { resolve(JSON.parse(stdout)); } catch (err) { reject(new Error(`macos_mem.py json: ${err.message}`)); }
    });
    child.stdin.end(JSON.stringify(payload));
  });
}

function parseUnixPs(raw) {
  const rows = [];
  for (const line of raw.split('\n')) {
    const trimmed = line.trim();
    if (!trimmed) continue;
    const match = trimmed.match(/^(\d+)\s+(\d+)\s+(\d+)\s+(\S+)\s+(.*)$/);
    if (!match) continue;
    rows.push({
      pid: Number(match[1]),
      ppid: Number(match[2]),
      rssBytes: Number(match[3]) * 1024,
      comm: match[4],
      args: match[5],
    });
  }
  return rows;
}

export async function snapshotWebkitPids() {
  if (process.platform !== 'darwin') return new Set();
  const raw = await runCmd('ps', ['-eo', 'pid=,ppid=,rss=,comm=,args=']);
  const set = new Set();
  for (const row of parseUnixPs(raw)) {
    if (row.args.includes('com.apple.WebKit.')) set.add(row.pid);
  }
  return set;
}

function classifyProcess(row, rootPid, bravePid) {
  if (row.pid === rootPid) return 'host';
  const text = `${row.comm} ${row.args}`;
  if (text.includes('com.apple.WebKit.WebContent') || text.includes('WebKitWebProcess')) {
    return 'webkit_content';
  }
  if (text.includes('com.apple.WebKit.Networking') || text.includes('WebKitNetworkProcess')) {
    return 'webkit_network';
  }
  if (text.includes('com.apple.WebKit.GPU') || text.includes('WebKitGPUProcess')) {
    return 'webkit_gpu';
  }
  if (text.includes('msedgewebview2')) {
    if (text.includes('--type=renderer')) return 'webkit_content';
    if (text.includes('--type=gpu-process')) return 'webkit_gpu';
    if (text.includes('--type=utility')) return 'webkit_network';
    return 'browser';
  }
  if (text.includes('--type=renderer')) return 'renderer';
  if (text.includes('--type=gpu-process')) return 'gpu';
  if (
    text.includes('--type=utility') ||
    text.includes('--type=zygote') ||
    text.includes('crashpad')
  ) {
    return 'utility';
  }
  if (bravePid && row.pid === bravePid) return 'browser';
  if (text.includes('Brave Browser') || text.includes('chromium') || text.includes('chrome')) {
    return 'browser';
  }
  return 'other';
}

function collectTree(rows, seedPids) {
  const byParent = new Map();
  for (const row of rows) {
    let list = byParent.get(row.ppid);
    if (!list) {
      list = [];
      byParent.set(row.ppid, list);
    }
    list.push(row.pid);
  }
  const found = new Set();
  const queue = [];
  for (const pid of seedPids) {
    if (pid && !found.has(pid)) {
      found.add(pid);
      queue.push(pid);
    }
  }
  while (queue.length > 0) {
    const cur = queue.shift();
    const children = byParent.get(cur);
    if (!children) continue;
    for (const child of children) {
      if (!found.has(child)) {
        found.add(child);
        queue.push(child);
      }
    }
  }
  return found;
}

function readLinuxSmapsRollup(pid, fallbackRssBytes) {
  try {
    const raw = readFileSync(`/proc/${pid}/smaps_rollup`, 'utf8');
    let pssKb = 0;
    let rssKb = 0;
    let privCleanKb = 0;
    let privDirtyKb = 0;
    for (const line of raw.split('\n')) {
      const m = line.match(/^(\w+):\s+(\d+)\s+kB/);
      if (!m) continue;
      const key = m[1];
      const val = Number(m[2]);
      if (key === 'Pss') pssKb = val;
      else if (key === 'Rss') rssKb = val;
      else if (key === 'Private_Clean') privCleanKb = val;
      else if (key === 'Private_Dirty') privDirtyKb = val;
    }
    const rssBytes = rssKb > 0 ? rssKb * 1024 : fallbackRssBytes;
    const fpBytes = pssKb > 0 ? pssKb * 1024 : rssBytes;
    const extraBytes = (privCleanKb + privDirtyKb) * 1024;
    return { fpBytes, rssBytes, extraBytes };
  } catch {
    return { fpBytes: fallbackRssBytes, rssBytes: fallbackRssBytes, extraBytes: 0 };
  }
}

function emptyBuckets() {
  return { host: 0, browser: 0, renderer: 0, gpu: 0, utility: 0, webkit_content: 0, webkit_network: 0, webkit_gpu: 0, other: 0 };
}

function summarize(rows, matchedPids, memByPid, rootPid, bravePid, metricKind) {
  const byKindFp = emptyBuckets();
  const byKindRss = emptyBuckets();
  const byKindExtra = emptyBuckets();
  const counts = { webkit_content: 0, webkit_network: 0, webkit_gpu: 0 };
  const processes = [];
  let totalFpBytes = 0;
  let totalRssBytes = 0;
  let totalExtraBytes = 0;

  for (const row of rows) {
    if (!matchedPids.has(row.pid)) continue;
    if (
      row.args.includes('perl -e alarm') ||
      row.comm === 'perl' ||
      row.args.includes('scd-soak-disclaim-spawn')
    ) {
      continue;
    }
    const kind = classifyProcess(row, rootPid, bravePid);
    const m = memByPid.get(row.pid) || {
      fpBytes: row.rssBytes,
      rssBytes: row.rssBytes,
      extraBytes: 0,
    };
    const fpBytes = m.fpBytes > 0 ? m.fpBytes : row.rssBytes;
    const rssBytes = m.rssBytes > 0 ? m.rssBytes : row.rssBytes;
    const extraBytes = m.extraBytes || 0;

    byKindFp[kind] = (byKindFp[kind] ?? 0) + fpBytes;
    byKindRss[kind] = (byKindRss[kind] ?? 0) + rssBytes;
    byKindExtra[kind] = (byKindExtra[kind] ?? 0) + extraBytes;
    if (kind in counts) counts[kind] += 1;
    totalFpBytes += fpBytes;
    totalRssBytes += rssBytes;
    totalExtraBytes += extraBytes;
    processes.push({ pid: row.pid, kind, fpBytes, rssBytes, extraBytes, comm: row.comm });
  }

  return {
    metricKind,
    processes,
    byKindFp,
    byKindRss,
    byKindExtra,
    counts,
    totalFpBytes,
    totalRssBytes,
    totalExtraBytes,
  };
}

async function sampleWindows(opts) {
  const { rootPid, bravePid, profileDir, dataDir } = opts;
  const psScript =
    'Get-CimInstance Win32_Process | Select-Object ProcessId,ParentProcessId,WorkingSetSize,PrivatePageCount,PagefileUsage,Name,CommandLine | ConvertTo-Json -Compress';
  const raw = await runCmd('powershell', ['-NoProfile', '-Command', psScript], 32 * 1024 * 1024);
  let parsed = [];
  try {
    const json = JSON.parse(raw || '[]');
    parsed = Array.isArray(json) ? json : [json];
  } catch {
    parsed = [];
  }
  const memByPid = new Map();
  const rows = parsed.map((p) => {
    const pid = Number(p.ProcessId ?? 0);
    const rssBytes = Number(p.WorkingSetSize ?? 0);
    const privBytes = Number(p.PrivatePageCount ?? 0) || Number(p.PagefileUsage ?? 0) * 1024 || rssBytes;
    memByPid.set(pid, { fpBytes: privBytes, rssBytes, extraBytes: 0 });
    return {
      pid,
      ppid: Number(p.ParentProcessId ?? 0),
      rssBytes,
      comm: String(p.Name ?? ''),
      args: String(p.CommandLine ?? ''),
    };
  });
  const matched = collectTree(rows, [rootPid, bravePid]);
  for (const row of rows) {
    if (profileDir && row.args.includes(profileDir)) matched.add(row.pid);
    if (dataDir && row.args.includes(dataDir)) matched.add(row.pid);
  }
  return summarize(rows, matched, memByPid, rootPid, bravePid, 'private_bytes');
}

export async function sampleProcesses(opts) {
  if (process.platform === 'win32') return sampleWindows(opts);
  const { rootPid, bravePid, profileDir, dataDir, baselineWebkitPids } = opts;
  const raw = await runCmd('ps', ['-eo', 'pid=,ppid=,rss=,comm=,args=']);
  const rows = parseUnixPs(raw);
  const matched = collectTree(rows, [rootPid, bravePid]);
  for (const row of rows) {
    if (profileDir && row.args.includes(profileDir)) matched.add(row.pid);
    if (dataDir && row.args.includes(dataDir)) matched.add(row.pid);
  }

  const memByPid = new Map();
  if (process.platform === 'darwin') {
    const webkitCandidates = !bravePid
      ? rows
          .filter((r) => r.args.includes('com.apple.WebKit.') && !baselineWebkitPids?.has(r.pid))
          .map((r) => r.pid)
      : [];
    const mac = await runPythonJson(MACOS_HELPER, {
      rootPid: rootPid || 0,
      pids: Array.from(matched),
      webkitCandidates,
    }).catch(() => ({ hostResp: 0, matchedWebkit: [], webkitResp: {}, mem: {} }));
    for (const pid of mac.matchedWebkit || []) matched.add(pid);
    for (const [k, v] of Object.entries(mac.mem || {})) {
      memByPid.set(Number(k), {
        fpBytes: Number(v.fpBytes || 0),
        rssBytes: Number(v.rssBytes || 0),
        extraBytes: Number(v.compressedBytes || 0),
      });
    }
    const res = summarize(rows, matched, memByPid, rootPid, bravePid, 'phys_footprint');
    res.hostResp = Number(mac.hostResp || 0);
    res.webkitResp = mac.webkitResp || {};
    return res;
  }

  for (const row of rows) {
    if (!matched.has(row.pid)) continue;
    memByPid.set(row.pid, readLinuxSmapsRollup(row.pid, row.rssBytes));
  }
  return summarize(rows, matched, memByPid, rootPid, bravePid, 'pss');
}
