#!/usr/bin/env python3
import os
import sys

sys.path.insert(0, "/private/tmp/claude-501/s/283008210176/scratchpad/agy/propsrows1")
import run_windows as rw


def main():
    # 1. One part beside a reason of time's with its Rebuild button (Watchdog, SOLID_TEST_HANG_SECONDS=1)
    rw.run_settle_window(
        "r2-time-rebuild",
        os.path.join(rw.REVIEW_DI_WIN, "s2-shell-5row-all.solid.unchecked"),
        "Shell 1",
        "elapsed time limit",
        extra_env={"SOLID_TEST_HANG_SECONDS": "1"},
        max_wait_s=30,
    )
    # 2. Law 1 check on ordinary part vs main's PNG
    rw.run_law1_window(
        "r2-law1-ordinary",
        os.path.join(rw.REVIEW_DI_WIN, "s2-ordinary.solid.unchecked"),
        os.path.join(rw.REVIEW_DI_WIN, "s2-main-ordinary-settled.png"),
        "Part 1",
    )


if __name__ == "__main__":
    main()
