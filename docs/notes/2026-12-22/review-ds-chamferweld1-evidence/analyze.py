import os

d = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-ds/tables"

def load(name):
    rows = {}
    order = []
    with open(f"{d}/{name}") as f:
        hdr = f.readline().strip().split("\t")
        for line in f:
            cols = line.rstrip("\n").split("\t")
            r = dict(zip(hdr, cols))
            rows[r["case"]] = r
            order.append(r["case"])
    return order, rows

print("=== ITEM 2 ===")
order, tr = load("trial-item2.tsv")
_, mn = load("main-item2.tsv")
tr_miss = [c for c in order if "MISS" in tr[c]["hold"]]
mn_miss = [c for c in order if "MISS" in mn[c]["hold"]]
route_diff = [c for c in order if tr[c]["route"] != mn[c]["route"] or tr[c]["sentence"] != mn[c]["sentence"]]
print(f"Total rows: {len(order)}")
print(f"Trial MISS count: {len(tr_miss)}")
for c in tr_miss:
    r = tr[c]
    m = mn[c]
    print(f"  TRIAL MISS: {c} | route={r['route']} | hold={r['hold']} | main_hold={m['hold']} | {r['sentence']}")
print(f"Main MISS count: {len(mn_miss)}")
for c in mn_miss[:20]:
    m = mn[c]
    print(f"  MAIN MISS: {c} | route={m['route']} | hold={m['hold']} | raw_v={m['raw_v']} err={m['v_err']} hand={m['hand_v']}")
print(f"Route/sentence diffs: {len(route_diff)}")
for c in route_diff:
    print(f"  ROUTE DIFF: {c} | trial={tr[c]['route']} ({tr[c]['sentence']}) | main={mn[c]['route']} ({mn[c]['sentence']})")

out_diffs = []
for c in order:
    if any(k in c for k in ["d=-0.00010", "d=+0.00000", "d=+0.00010"]):
        for col in ["route", "raw_v", "written_v", "v_err", "raw_a", "written_a", "a_err", "centre", "c_err", "sentence"]:
            if tr[c][col] != mn[c][col]:
                out_diffs.append((c, col, tr[c][col], mn[c][col]))
print(f"Outside-band/equality diffs (-1e-4, 0, +1e-4): {len(out_diffs)}")
for x in out_diffs[:10]:
    print("  OUT DIFF:", x)

print("\n=== ITEM 3 ===")
order3, tr3 = load("trial-item3.tsv")
_, mn3 = load("main-item3.tsv")
tr3_miss = [c for c in order3 if "MISS" in tr3[c]["hold"]]
mn3_miss = [c for c in order3 if "MISS" in mn3[c]["hold"]]
rd3 = [c for c in order3 if tr3[c]["route"] != mn3[c]["route"] or tr3[c]["sentence"] != mn3[c]["sentence"]]
print(f"Total rows: {len(order3)}, Trial MISS: {len(tr3_miss)}, Main MISS: {len(mn3_miss)}, Route diffs: {len(rd3)}")
for c in tr3_miss:
    print("  TR3 MISS:", c, tr3[c]["hold"], tr3[c]["route"])
for c in rd3:
    print("  TR3 RDIFF:", c, tr3[c]["route"], mn3[c]["route"])
undo_diffs = []
for c in order3:
    if "undo_step0_out" in c or "undo_step2_undo_out" in c or "undo_step4_undo_out2" in c:
        for col in ["route", "raw_v", "written_v", "v_err", "raw_a", "a_err", "c_err"]:
            if tr3[c][col] != mn3[c][col]:
                undo_diffs.append((c, col, tr3[c][col], mn3[c][col]))
print(f"Undo/redo outside-band diffs vs main: {len(undo_diffs)}")
reopen_diffs = []
for c in order3:
    if c.endswith(" new"):
        co = c[:-4] + " open"
        for col in ["route", "raw_v", "written_v", "v_err", "raw_a", "written_a", "a_err", "centre", "c_err", "sentence"]:
            if tr3[c][col] != tr3[co][col]:
                reopen_diffs.append((c, col, tr3[c][col], tr3[co][col]))
print(f"Trial save/reopen diffs: {len(reopen_diffs)}")

print("\n=== ITEM 4 ORDINARY ===")
o4, tr4 = load("trial-item4-ordinary.tsv")
_, mn4 = load("main-item4-ordinary.tsv")
d4 = []
for c in o4:
    for col in ["route", "raw_v", "written_v", "v_err", "raw_a", "written_a", "a_err", "centre", "c_err", "sentence"]:
        if tr4[c][col] != mn4[c][col]:
            d4.append((c, col, tr4[c][col], mn4[c][col]))
print(f"Ordinary count: {len(o4)}, exact diffs vs main: {len(d4)}")
for x in d4[:15]:
    print("  ORD DIFF:", x)

print("\n=== ITEM 4 FAILURES ===")
o4f, tr4f = load("trial-item4-failures.tsv")
_, mn4f = load("main-item4-failures.tsv")
d4f_route = [(c, tr4f[c]["route"], mn4f[c]["route"], tr4f[c]["sentence"], mn4f[c]["sentence"]) for c in o4f if tr4f[c]["route"] != mn4f[c]["route"] or tr4f[c]["sentence"] != mn4f[c]["sentence"]]
print(f"Failure probe count: {len(o4f)}, route/sentence diffs vs main: {len(d4f_route)}")
for x in d4f_route:
    print("  FAIL RDIFF:", x)

if os.path.exists(f"{d}/main-item4-tracked.tsv"):
    print("\n=== ITEM 4 TRACKED 30 ===")
    o4t, tr4t = load("trial-item4-tracked.tsv")
    _, mn4t = load("main-item4-tracked.tsv")
    d4t = []
    for c in o4t:
        for col in ["route", "raw_v", "written_v", "v_err", "raw_a", "written_a", "a_err", "centre", "c_err", "sentence"]:
            if tr4t[c][col] != mn4t[c][col]:
                d4t.append((c, col, tr4t[c][col], mn4t[c][col]))
    print(f"Tracked count: {len(o4t)}, exact diffs vs main: {len(d4t)}")
    for x in d4t[:15]:
        print("  TRACKED DIFF:", x)

print("\n=== ITEM 5 ===")
o5, tr5 = load("trial-item5.tsv")
_, mn5 = load("main-item5.tsv")
tr5_miss = [c for c in o5 if "MISS" in tr5[c]["hold"]]
mn5_miss = [c for c in o5 if "MISS" in mn5[c]["hold"]]
print(f"Total rows: {len(o5)}, Trial MISS: {len(tr5_miss)}, Main MISS: {len(mn5_miss)}")
for c in tr5_miss:
    r = tr5[c]
    m = mn5[c]
    print(f"  TR5 MISS: {c} | route={r['route']} | hold={r['hold']} | main_hold={m['hold']} | raw_v={r['raw_v']} err={r['v_err']} hand={r['hand_v']} | raw_a={r['raw_a']} a_err={r['a_err']} hand_a={r['hand_a']}")
