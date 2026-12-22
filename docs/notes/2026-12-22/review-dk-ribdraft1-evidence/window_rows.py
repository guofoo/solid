import sys
from pathlib import Path
from window_replay import opened

BRANCH = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewRm")
MAIN = Path("/Users/edwardtan/git/solid-new/.worktrees/new/reviewSm")
SAVED = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dk/saved_branch")

ROWS = [
    ("rowA", "rowA_outward_boss_t2_2open.solid"),
    ("rowB", "rowB_loft_pocket_t1_1open.solid"),
    ("rowC", "rowC_finechamfer_ribyz_t2_2open.solid"),
]

for wt, tag in [(BRANCH, "branch"), (MAIN, "main")]:
    for rtag, fname in ROWS:
        p = SAVED / fname
        assert p.exists(), p
        # Copy to win/ so we never mutate saved_branch copy
        work = SAVED.parent / "win" / f"{rtag}_{tag}.solid"
        work.write_text(p.read_text())
        with opened(wt, work, f"{rtag}_{tag}") as w:
            w.expect('button "Shell 1"')
            w.press("Shell 1")
            props = w.settled_properties(f"{rtag}_{tag}")
            kept = [t for t in props if "mm" in t or "about" in t or "approx" in t.lower() or "could not" in t.lower() or "did not" in t.lower()]
            print(f"[{tag}] {rtag}: {kept}", flush=True)
