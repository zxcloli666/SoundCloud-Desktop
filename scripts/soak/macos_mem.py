import ctypes
import json
import re
import subprocess
import sys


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


LIB = ctypes.CDLL("/usr/lib/libSystem.B.dylib")
RESP_FN = LIB.responsibility_get_pid_responsible_for_pid
RESP_FN.argtypes = [ctypes.c_int]
RESP_FN.restype = ctypes.c_int

RUSAGE_FN = LIB.proc_pid_rusage
RUSAGE_FN.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.c_void_p]
RUSAGE_FN.restype = ctypes.c_int

HEADER_RE = re.compile(r"\[(\d+)\]:")
TOTAL_RE = re.compile(r"^\s*(\d+)\s+B\s+(\d+)\s+B\s+\d+\s+B\s+\d+\s+B\s+\d+\s+TOTAL\s*$")
AUX_FP_RE = re.compile(r"^\s*phys_footprint:\s*(\d+)\s+B\s*$")


def read_rusage(pid):
    info = RusageInfoV4()
    if RUSAGE_FN(pid, 4, ctypes.byref(info)) == 0:
        return int(info.ri_phys_footprint), int(info.ri_resident_size)
    return 0, 0


def read_footprint_swapped(pids):
    if not pids:
        return {}
    cmd = ["footprint", "--swapped", "-f", "bytes"]
    for p in pids:
        cmd.extend(["-p", str(p)])
    try:
        res = subprocess.run(cmd, capture_output=True, text=True, timeout=10)
    except Exception:
        return {}
    out = {}
    cur_pid = None
    for line in res.stdout.splitlines():
        hm = HEADER_RE.search(line)
        if hm and "Footprint:" in line:
            cur_pid = int(hm.group(1))
            out.setdefault(cur_pid, [0, 0])
            continue
        if cur_pid is None:
            continue
        tm = TOTAL_RE.match(line)
        if tm:
            out[cur_pid][0] = int(tm.group(1))
            out[cur_pid][1] = int(tm.group(2))
            continue
        am = AUX_FP_RE.match(line)
        if am and out[cur_pid][0] == 0:
            out[cur_pid][0] = int(am.group(1))
    return out


def main():
    req = json.loads(sys.stdin.read())
    root_pid = int(req.get("rootPid") or 0)
    base_pids = [int(p) for p in req.get("pids") or []]
    wk_candidates = [int(p) for p in req.get("webkitCandidates") or []]

    host_resp = int(RESP_FN(root_pid)) if root_pid > 0 else 0
    matched_wk = []
    webkit_resp = {}
    if root_pid > 0 and wk_candidates:
        for pid in wk_candidates:
            resp = int(RESP_FN(pid))
            if resp == root_pid:
                matched_wk.append(pid)
                webkit_resp[str(pid)] = resp

    all_pids = sorted(set(base_pids) | set(matched_wk))
    swapped_map = read_footprint_swapped(all_pids)
    mem = {}
    for pid in all_pids:
        fp_b, rss_b = read_rusage(pid)
        sw_fp_b, sw_b = swapped_map.get(pid, (0, 0))
        if fp_b == 0 and sw_fp_b > 0:
            fp_b = sw_fp_b
        mem[str(pid)] = {
            "fpBytes": fp_b,
            "rssBytes": rss_b,
            "compressedBytes": sw_b,
        }

    print(
        json.dumps(
            {
                "hostResp": host_resp,
                "matchedWebkit": matched_wk,
                "webkitResp": webkit_resp,
                "mem": mem,
            }
        )
    )


if __name__ == "__main__":
    main()
