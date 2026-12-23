#!/usr/bin/env python3
import os, subprocess, sys, time
from pathlib import Path

tag = sys.argv[1]
bin_dir = Path(sys.argv[2])
out_dir = Path(sys.argv[3])
out_dir.mkdir(parents=True, exist_ok=True)
files_dir = out_dir.parent / "files" / f"dn-{tag}"
files_dir.mkdir(parents=True, exist_ok=True)

probes = [
    ("dr2_item1", [str(bin_dir / "p_dr2_item1"), tag]),
    ("dr2_item4", [str(bin_dir / "p_dr2_item4"), tag]),
    ("dr2_item4b", [str(bin_dir / "p_dr2_item4b"), tag]),
    ("dr2_item4c", [str(bin_dir / "p_dr2_item4c"), tag]),
    ("dr2_item5_6_7", [str(bin_dir / "p_dr2_item5_6_7"), tag]),
    ("dr_item3_4", [str(bin_dir / "p_dr_item3_4")]),
    ("dr_item3_4b", [str(bin_dir / "p_dr_item3_4b")]),
    ("dr_item3_4c", [str(bin_dir / "p_dr_item3_4c")]),
    ("dn_item3", [str(bin_dir / "p_dnprobe"), "item3", str(out_dir / f"dn_item3-{tag}.tsv")]),
    ("dn_item5", [str(bin_dir / "p_dnprobe"), "item5", str(out_dir / f"dn_item5-{tag}.tsv")]),
    ("dn_s1", [str(bin_dir / "p_dnprobe"), "s1", str(out_dir / f"dn_s1-{tag}.tsv"), str(files_dir / "s1")]),
    ("dn_cl", [str(bin_dir / "p_dnprobe"), "cl", str(out_dir / f"dn_cl-{tag}.tsv")]),
    ("dn_bare", [str(bin_dir / "p_dnprobe"), "bare", str(out_dir / f"dn_bare-{tag}.tsv")]),
    ("dn_chain", [str(bin_dir / "p_dnprobe"), "chain", str(out_dir / f"dn_chain-{tag}.tsv")]),
]

log_path = out_dir / f"fast-runs-{tag}.tsv"
total_cpu = 0.0
with log_path.open("w") as log:
    log.write("probe\tstart\texit\tcpu_s\tuser_s\tsys_s\twall_s\tlines\n")
    for name, cmd in probes:
        start_str = time.strftime("%a %b %d %H:%M:%S %Z %Y")
        t0 = time.monotonic()
        out_path = out_dir / f"{name}-{tag}.tsv"
        err_path = out_dir / f"{name}-{tag}.err"
        with out_path.open("wb") as fout, err_path.open("wb") as ferr:
            p = subprocess.Popen(cmd, stdout=fout, stderr=ferr)
            _, status, ru = os.wait4(p.pid, 0)
        wall = time.monotonic() - t0
        rc = os.waitstatus_to_exitcode(status)
        cpu = ru.ru_utime + ru.ru_stime
        total_cpu += cpu
        lines = sum(1 for _ in out_path.open("rb"))
        line = f"{name}\t{start_str}\t{rc}\t{cpu:.3f}\t{ru.ru_utime:.3f}\t{ru.ru_stime:.3f}\t{wall:.3f}\t{lines}\n"
        log.write(line)
        log.flush()
        print(line.strip(), flush=True)
    print(f"TOTAL_FAST_{tag}\tcpu_s={total_cpu:.3f}", flush=True)
