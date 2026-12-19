#!/usr/bin/env python3
"""Parse cargo test, volumes.sh, and demos.sh logs into summary metrics."""
import re
import sys

def parse_cargo_test(path):
    passed = failed = ignored = 0
    suites = 0
    with open(path) as f:
        for line in f:
            m = re.search(r"test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored;", line)
            if m:
                suites += 1
                passed += int(m.group(2))
                failed += int(m.group(3))
                ignored += int(m.group(4))
    print(f"{path}: suites={suites} passed={passed} failed={failed} ignored={ignored}")

if __name__ == "__main__":
    for p in sys.argv[1:]:
        parse_cargo_test(p)
