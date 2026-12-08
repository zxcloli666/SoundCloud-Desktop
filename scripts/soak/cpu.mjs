import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';

const MACOS_CPU_PY = `
import ctypes, json, sys

class Timebase(ctypes.Structure):
    _fields_ = [("numer", ctypes.c_uint32), ("denom", ctypes.c_uint32)]

class RusageInfoV4(ctypes.Structure):
    _fields_ = [
        ("ri_uuid", ctypes.c_uint8 * 16),
        ("ri_user_time", ctypes.c_uint64),
        ("ri_system_time", ctypes.c_uint64),
        ("ri_pkg_idle_wkups", ctypes.c_uint64),
        ("ri_interrupt_wkups", ctypes.c_uint64),
        ("ri_pageins", ctypes.c_uint64),
        ("ri_wired_size", ctypes.c_uint64),
        ("ri_resident_size", ctypes.c_uint64),
        ("ri_phys_footprint", ctypes.c_uint64),
        ("ri_proc_start_abstime", ctypes.c_uint64),
        ("ri_proc_exit_abstime", ctypes.c_uint64),
        ("ri_child_user_time", ctypes.c_uint64),
        ("ri_child_system_time", ctypes.c_uint64),
        ("ri_child_pkg_idle_wkups", ctypes.c_uint64),
        ("ri_child_interrupt_wkups", ctypes.c_uint64),
        ("ri_child_pageins", ctypes.c_uint64),
        ("ri_child_elapsed_abstime", ctypes.c_uint64),
        ("ri_diskio_bytesread", ctypes.c_uint64),
        ("ri_diskio_byteswritten", ctypes.c_uint64),
        ("ri_cpu_time_qos_default", ctypes.c_uint64),
        ("ri_cpu_time_qos_maintenance", ctypes.c_uint64),
        ("ri_cpu_time_qos_background", ctypes.c_uint64),
        ("ri_cpu_time_qos_utility", ctypes.c_uint64),
        ("ri_cpu_time_qos_legacy", ctypes.c_uint64),
        ("ri_cpu_time_qos_user_initiated", ctypes.c_uint64),
        ("ri_cpu_time_qos_user_interactive", ctypes.c_uint64),
        ("ri_billed_system_time", ctypes.c_uint64),
        ("ri_serviced_system_time", ctypes.c_uint64),
        ("ri_logical_writes", ctypes.c_uint64),
        ("ri_lifetime_max_phys_footprint", ctypes.c_uint64),
        ("ri_instructions", ctypes.c_uint64),
        ("ri_cycles", ctypes.c_uint64),
        ("ri_billed_energy", ctypes.c_uint64),
        ("ri_serviced_energy", ctypes.c_uint64),
        ("ri_interval_max_phys_footprint", ctypes.c_uint64),
        ("ri_runnable_time", ctypes.c_uint64),
    ]

lib = ctypes.CDLL("/usr/lib/libSystem.B.dylib")
tb = Timebase()
lib.mach_timebase_info(ctypes.byref(tb))
rusage_fn = lib.proc_pid_rusage
rusage_fn.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.c_void_p]
rusage_fn.restype = ctypes.c_int

pids = json.loads(sys.stdin.read())
out = {}
for p in pids:
    info = RusageInfoV4()
    if rusage_fn(int(p), 4, ctypes.byref(info)) == 0:
        ticks = int(info.ri_user_time) + int(info.ri_system_time)
        out[str(p)] = (ticks * tb.numer) // max(1, tb.denom)
print(json.dumps(out))
`;

let cachedLinuxHz = 0;

function linuxClockHz() {
  if (cachedLinuxHz > 0) return cachedLinuxHz;
  try {
    cachedLinuxHz = Number(execFileSync('getconf', ['CLK_TCK'], { encoding: 'utf8' }).trim()) || 100;
  } catch {
    cachedLinuxHz = 100;
  }
  return cachedLinuxHz;
}

function readLinuxCpuNs(pids) {
  const hz = linuxClockHz();
  const out = {};
  for (const pid of pids) {
    try {
      const raw = readFileSync(`/proc/${pid}/stat`, 'utf8');
      const close = raw.lastIndexOf(')');
      if (close < 0) continue;
      const fields = raw.slice(close + 2).trim().split(/\s+/);
      const utime = Number(fields[11] || 0);
      const stime = Number(fields[12] || 0);
      out[String(pid)] = Math.round(((utime + stime) / hz) * 1e9);
    } catch {}
  }
  return out;
}

function readWindowsCpuNs(pids) {
  const list = pids.join(',');
  const ps = `Get-Process -Id @(${list}) -ErrorAction SilentlyContinue | ForEach-Object { [PSCustomObject]@{ Id = $_.Id; Ns = [int64]($_.TotalProcessorTime.TotalMilliseconds * 1000000) } } | ConvertTo-Json -Compress`;
  try {
    const raw = execFileSync('powershell', ['-NoProfile', '-Command', ps], {
      encoding: 'utf8',
      timeout: 8000,
    }).trim();
    if (!raw) return {};
    const parsed = JSON.parse(raw);
    const items = Array.isArray(parsed) ? parsed : [parsed];
    const out = {};
    for (const item of items) out[String(item.Id)] = Number(item.Ns || 0);
    return out;
  } catch {
    return {};
  }
}

export function readCpuNs(pids) {
  if (!pids.length) return {};
  if (process.platform === 'darwin') {
    const raw = execFileSync('python3', ['-c', MACOS_CPU_PY], {
      input: JSON.stringify(pids),
      encoding: 'utf8',
      timeout: 5000,
    });
    return JSON.parse(raw);
  }
  if (process.platform === 'win32') return readWindowsCpuNs(pids);
  return readLinuxCpuNs(pids);
}
