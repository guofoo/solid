"""Tables from results.jsonl: the placements, the keys, and the counts."""
import json, re, sys, collections
D = "/private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1"
recs = {}
for line in open(f"{D}/results.jsonl"):
    r = json.loads(line)
    recs[(r["kind"], r["route"], r["state"], r["key"])] = r   # a later run of a cell replaces an earlier

def short(bar):
    bar = re.sub(r"\. Sketch 1 (has \d+ degrees? of freedom left|is fully constrained).*$", r". [\1]", bar)
    bar = re.sub(r"Saved /\S+", "Saved <path>", bar)
    return bar

def dimval(r):
    """The value in the saved file of the dimension this cell placed (or the one it changed)."""
    nd = r.get("new_dims") or []
    if nd:
        return ",".join(f"{d['type']}={d['value']:g}" for d in nd)
    ch = r.get("changed_dims") or []
    if ch:
        return "changed:" + ",".join(f"{d['type']}={d['value']:g}" for d in ch)
    return "none placed"

def placement_class(r):
    p = r.get("placed", {})
    bar = p.get("bar", "")
    if "error" in r: return "error"
    if not r.get("new_dims"):
        return "refused"
    if "(reference)" in bar: return "reference"
    return "placed"

kinds = list(dict.fromkeys(k[0] for k in recs))
keys = ["none", "digits", "digits_return", "return", "tab", "escape", "click_empty", "click_next_line", "size_field_12_return"]

# 1. placements
with open(f"{D}/table-placement.tsv", "w") as f:
    f.write("kind\troute\tstate\tclass\tbar at placement\tfocus\tValue field\tselected (Properties)\tsaved file\n")
    for kind in kinds:
        for route in ["tool", "picks"]:
            for state in ["free", "last", "over"]:
                r = recs.get((kind, route, state, "none"))
                if not r: continue
                p = r.get("placed", {})
                v = p.get("value")
                vf = "none" if not v else f"{v['text']}{' focused' if v['focused'] else ''}{' sel ' + v['sel'] if v['sel'] else ''}"
                sel = p.get("picked", "").split(" | ", 1)[1] if " | " in p.get("picked", "") else "(nothing)"
                f.write(f"{kind}\t{route}\t{state}\t{placement_class(r)}\t{short(p.get('bar',''))}\t{p.get('focus')}\t{vf}\t{sel}\t{dimval(r)}\n")

# 2. keys
outcome = collections.Counter()
by_key = collections.defaultdict(collections.Counter)
with open(f"{D}/table-keys.tsv", "w") as f:
    f.write("kind\troute\tstate\tkey\tplacement\tbar after the key\tfocus after\tValue field after\tbar after Save\tsaved value\toutcome\n")
    for kind in kinds:
        for route in ["tool", "picks"]:
            for state in ["free", "last", "over"]:
                for key in keys:
                    r = recs.get((kind, route, state, key))
                    if not r: continue
                    a = r.get("after", {})
                    v = a.get("value")
                    vf = "none" if not v else f"{v['text']}{' focused' if v['focused'] else ''}"
                    val = dimval(r)
                    pc = placement_class(r)
                    # Did the key set 12?
                    twelve = bool(re.search(r"=12(?![\d.])", val)) or bool(re.search(r"=12(?![\d.])", val.replace("changed:", "")))
                    if "error" in r: oc = "error"
                    elif pc != "placed": oc = f"{pc}"
                    elif key in ("digits", "digits_return", "size_field_12_return"):
                        oc = "12 set" if twelve else "12 lost"
                    else:
                        oc = "12 set" if twelve else "value kept"
                    outcome[(key, pc, oc)] += 1
                    by_key[key][oc] += 1
                    f.write(f"{kind}\t{route}\t{state}\t{key}\t{pc}\t{short(a.get('bar',''))}\t{a.get('focus')}\t{vf}\t{short(r.get('save_bar',''))}\t{val}\t{oc}\n")

print("cells:", len(recs), " errors:", sum(1 for r in recs.values() if "error" in r))
print("\nplacement classes (key=none):")
pcs = collections.Counter((k[1], k[2], placement_class(r)) for k, r in recs.items() if k[3] == "none")
for k, n in sorted(pcs.items()): print("  ", k, n)
print("\nby route and key (placed cells only):")
rk = collections.Counter()
for line in open(f"{D}/table-keys.tsv").read().splitlines()[1:]:
    f = line.split("\t")
    if f[4] == "placed": rk[(f[1], f[3], f[10])] += 1
for k in sorted(rk): print("  ", k, rk[k])
print("\nby key:")
for key in keys:
    print("  ", key, dict(by_key[key]))
