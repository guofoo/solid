#!/usr/bin/env python3
"""Summarize cargo test logs: passed, failed, ignored, real seconds."""
import re, sys
from pathlib import Path

for arg in sys.argv[1:]:
    txt = Path(arg).read_text(errors="ignore")
    p = f = ig = 0
    suites = 0
    for m in re.finditer(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;", txt):
        p += int(m.group(1)); f += int(m.group(2)); ig += int(m.group(3)); suites += 1
    rt = re.search(r"^real\s+([0-9.]+)", txt, re.M)
    real = rt.group(1) if rt else "?"
    print(f"{Path(arg).name:32s} | suites={suites:2d} | passed={p:4d} failed={f:2d} ignored={ig:2d} | real={real}s")
