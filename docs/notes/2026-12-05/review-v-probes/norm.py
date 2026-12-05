#!/usr/bin/env python3
"""Independent moves-only check.

Old side: old view.rs + old picking.rs + old sketch.rs (the three files touched that existed).
New side: new view.rs + new picking.rs + new sketch.rs + every new module.

Normalisation of each line: strip, collapse internal whitespace; drop blank lines; strip a leading
visibility (pub(super) / pub(crate) / pub(in ...) / pub) - recorded separately; drop `use`/`mod`
statements (multi-line use blocks included) - recorded separately.

Then: (a) multiset difference of normalised lines; (b) a sequence check: the new lines, file by
file, are covered greedily by the longest runs of consecutive old lines (each old line used at
most once); report each run (so reorderings show as run boundaries), uncovered new lines and
unused old lines.
"""
import re, sys, collections, os

ROOT = sys.argv[1]
OLD = [f"{ROOT}/oldtree/crates/viewport/src/view.rs",
       f"{ROOT}/oldtree/crates/viewport/src/view/picking.rs",
       f"{ROOT}/oldtree/crates/viewport/src/view/sketch.rs"]
NEWD = f"{ROOT}/new/crates/viewport/src/view"
NEW = [f"{ROOT}/new/crates/viewport/src/view.rs"] + [
    f"{NEWD}/{n}" for n in ["picking.rs", "sketch.rs", "camera.rs", "drag.rs", "draw.rs", "events.rs",
                            "reference.rs", "scene.rs", "script.rs", "selection.rs", "shaders.rs", "state.rs"]]

VIS = re.compile(r'^pub(\((super|crate|self|in [^)]*)\))?\s+')

def norm(files):
    out, uses, vis = [], [], []
    for f in files:
        in_use = False
        for i, raw in enumerate(open(f).read().split('\n'), 1):
            s = ' '.join(raw.split())
            if not s:
                continue
            m = VIS.match(s)
            stripped = s
            if m:
                stripped = s[m.end():]
            if in_use:
                uses.append((f, i, s))
                if s.endswith(';'):
                    in_use = False
                continue
            if stripped.startswith('use ') and not stripped.startswith('use mod.'):
                uses.append((f, i, s))
                in_use = not s.endswith(';')
                continue
            if stripped.startswith('mod ') and s.endswith(';'):
                uses.append((f, i, s))
                continue
            if m:
                vis.append((f, i, s[:m.end()].strip(), stripped))
            out.append((f, i, stripped))
    return out, uses, vis

o, ou, ov = norm(OLD)
n, nu, nv = norm(NEW)
short = lambda f: f.split('/src/')[1]

print(f"old normalised lines {len(o)}, new {len(n)}")
co = collections.Counter(x[2] for x in o)
cn = collections.Counter(x[2] for x in n)
only_old = co - cn
only_new = cn - co
print("\n== lines only in OLD (multiset) ==")
for x in o:
    if only_old[x[2]] > 0:
        only_old[x[2]] -= 1
        print(f"  {short(x[0])}:{x[1]}: {x[2]}")
print("\n== lines only in NEW (multiset) ==")
for x in n:
    if only_new[x[2]] > 0:
        only_new[x[2]] -= 1
        print(f"  {short(x[0])}:{x[1]}: {x[2]}")

# sequence check
olines = [x[2] for x in o]
pos = collections.defaultdict(list)
for j, l in enumerate(olines):
    pos[l].append(j)
used = [False] * len(olines)
runs, uncovered = [], []
by_file = collections.OrderedDict()
for x in n:
    by_file.setdefault(x[0], []).append(x)
for f, xs in by_file.items():
    i = 0
    while i < len(xs):
        best = (0, None)
        for j in pos.get(xs[i][2], []):
            if used[j]:
                continue
            k = 0
            while i + k < len(xs) and j + k < len(olines) and not used[j + k] and olines[j + k] == xs[i + k][2]:
                k += 1
            if k > best[0]:
                best = (k, j)
        if best[0] == 0:
            uncovered.append(xs[i]); i += 1; continue
        k, j = best
        for t in range(k):
            used[j + t] = True
        runs.append((short(f), xs[i][1], xs[i + k - 1][1], short(o[j][0]), o[j][1], o[j + k - 1][1], k))
        i += k
print(f"\n== runs: {len(runs)} (new file:lines <- old file:lines, count) ==")
for r in runs:
    print(f"  {r[0]}:{r[1]}-{r[2]} <- {r[3]}:{r[4]}-{r[5]} ({r[6]})")
print("\n== new lines not covered by any run ==")
for x in uncovered:
    print(f"  {short(x[0])}:{x[1]}: {x[2]}")
print("\n== old lines not used by any run ==")
for j, u in enumerate(used):
    if not u:
        print(f"  {short(o[j][0])}:{o[j][1]}: {olines[j]}")

print("\n== use/mod lines OLD ==")
for x in ou: print(f"  {short(x[0])}:{x[1]}: {x[2]}")
print("\n== use/mod lines NEW ==")
for x in nu: print(f"  {short(x[0])}:{x[1]}: {x[2]}")

# visibility per item: map stripped line -> visibility, old vs new
vo = collections.defaultdict(list)
for f, i, v, s in ov: vo[s].append(v)
vn = collections.defaultdict(list)
for f, i, v, s in nv: vn[s].append((v, short(f), i))
print("\n== visibility changes (new visible line vs old) ==")
# lines in new that carry visibility
for f, i, v, s in nv:
    olds = vo.get(s)
    if olds and v in olds:
        continue
    print(f"  {short(f)}:{i}: {v}  [old: {olds or 'private'}]  {s[:110]}")
print("\n== lines with visibility in OLD that have none in NEW ==")
newvis = collections.Counter(s for f, i, v, s in nv)
for f, i, v, s in ov:
    if newvis[s] > 0:
        newvis[s] -= 1
    else:
        print(f"  {short(f)}:{i}: {v} {s[:110]}")
