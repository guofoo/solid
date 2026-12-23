"""Item 1: law 1 on both trees. Same document, same clicks, three window sizes, every row."""
import os, sys, threading, json
sys.path.insert(0, os.path.dirname(__file__))
from wl import Win, note, png_diff, R

WT = "/Users/edwardtan/git/solid-new/.worktrees/new/reviewP"
PARTS = [
    "samples/flange.solid", "samples/bracket.solid", "samples/plate.solid",
    "samples/handle-and-funnel.solid", "demos/fixtures/history-plate.solid",
    "demos/fixtures/v034-shaft.solid", "demos/fixtures/v034-sheave.solid",
    "tools/gate/parts/enclosure.solid", "tools/gate/parts/knob2.solid",
    "app/tests/data/exchange-coupon.solid",
]
SIZES = [(1320, 820), (960, 700), (1600, 1000), (560, 640)]
if len(sys.argv) > 1:
    PARTS = [p for p in PARTS if any(a in p for a in sys.argv[1:])]


def run(tree, part, out):
    tag = "law1-" + os.path.basename(part).replace(".solid", "")
    w = Win(tree, tag, os.path.join(WT, part))
    shots = []
    try:
        w.settle()
        for (sw, sh) in SIZES:
            w.resize(sw, sh)
            w.settle()
            rows = w.rows()
            seen = {}
            for name in rows:
                k = seen.get(name, 0)
                seen[name] = k + 1
                try:
                    w.press(name, k)
                except RuntimeError as e:
                    note(f"SKIP {tree} {tag} {sw}x{sh} {name!r}: {e}")
                    shots.append((f"{sw}x{sh}", name, k, None))
                    continue
                w.settle()
                png = os.path.join(w.dir, f"{sw}x{sh}-{len(shots):02d}.png")
                w.grab(png)
                with open(png[:-4] + ".props.txt", "w") as f:
                    f.write(w.props())
                shots.append((f"{sw}x{sh}", name, k, png))
    except Exception as e:
        note(f"ERROR {tree} {tag}: {e!r}")
    finally:
        w.quit()
    out[tree] = shots


results = []
for part in PARTS:
    out = {}
    ts = [threading.Thread(target=run, args=(t, part, out)) for t in ("trial", "main")]
    for t in ts:
        t.start()
    for t in ts:
        t.join()
    a, b = out.get("trial", []), out.get("main", [])
    if [(s, n, k) for s, n, k, _ in a] != [(s, n, k) for s, n, k, _ in b]:
        note(f"MISMATCH of clicks on {part}: trial {len(a)} main {len(b)}")
    for (s, n, k, pa), (_, _, _, pb) in zip(a, b):
        if pa is None or pb is None:
            note(f"LAW1 {part} {s} row={n!r}#{k} skipped trial={pa} main={pb}")
            continue
        d, box = png_diff(pa, pb)
        pt = open(pa[:-4] + ".props.txt").read() == open(pb[:-4] + ".props.txt").read()
        results.append((part, s, n, k, d, box, pt))
        note(f"LAW1 {part} {s} row={n!r}#{k} pixels_differing={d} box={box} props_tree_same={pt}")

with open(os.path.join(R, "tables", "law1.txt"), "a") as f:
    for r in results:
        f.write("\t".join(str(x) for x in r) + "\n")
tot = len(results)
bad = [r for r in results if r[4] != 0]
note(f"LAW1 SUMMARY frames={tot} differing={len(bad)}")
