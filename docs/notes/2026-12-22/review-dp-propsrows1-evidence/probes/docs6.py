"""Item 6: documents in windows on the trial (or main). Every panel state from the click to the
settle is recorded (ui polled; every loop bounded).
Usage: docs6.py TREE TAG PART ROW [FIELD VALUE] [--want TEXT]"""
import os, re, sys, time, json
sys.path.insert(0, os.path.dirname(__file__))
from wl import Win, note

args = sys.argv[1:]
want = None
if "--want" in args:
    i = args.index("--want"); want = args[i + 1]; del args[i:i + 2]
tree, tag, part, row = args[:4]
field = args[4] if len(args) > 4 else None
value = args[5] if len(args) > 5 else None

PAT = re.compile(r'#(\w+) (\w+)(?: "([^"]*)"|( =".*?"))?.*? (-?\d+),(-?\d+) (\d+)x(\d+)')


def snap(w):
    p = w.props()
    lines = p.splitlines()
    out = {}
    def find(pred):
        for ln in lines:
            if pred(ln):
                m = re.search(r' (-?\d+),(-?\d+) (\d+)x(\d+)', ln)
                return (tuple(int(v) for v in m.groups()) if m else None), ln
        return None, None
    out["ph"], _ = find(lambda l: "position" in l and "static_text" in l and "(mm)" in l and "Size" not in l)
    out["rb"], _ = find(lambda l: 'button "Rebuild"' in l)
    # build_state: the static_text right after the mass note's scroll bar or the Rebuild button
    bs = None
    for k, ln in enumerate(lines):
        if ("approximate" in ln or "checking" in ln or "building" in ln or "could not" in ln or "The " in ln) and "static_text" in ln:
            bs = ln
    out["bs_line"] = bs
    m = re.search(r' (-?\d+),(-?\d+) (\d+)x(\d+)', bs or "")
    out["bs"] = tuple(int(v) for v in m.groups()) if m else None
    return out, p


def field_node(w, label):
    lines = w.props().splitlines()
    for k, ln in enumerate(lines):
        if f'static_text "{label}"' in ln:
            for ln2 in lines[k + 1:k + 4]:
                m = re.match(r'\s*#(\w+) text_field', ln2)
                if m:
                    return m.group(1)
    return None


w = Win(tree, tag, part)
states = []
try:
    w.settle()
    w.press(row)
    if field:
        w.settle()
        nid = field_node(w, field)
        assert nid, f"no field {field}"
        def val():
            rcj, nodej = w.rc("ui", f"node={nid}", "json=1")
            nodes = json.loads(nodej)["trees"][0]["nodes"]
            return [n for n in nodes if n["id"] == nid][0]["value"]
        before = val()
        rc, out = w.rc("ui", "type", f"node={nid}", f"t={value}", "from=0", f"to={len(before)}")
        after_v = val()
        note(f"typed into {field} node {nid}: before={before!r} rc={rc} readback={after_v!r}")
        assert after_v == value, f"field reads {after_v!r}, not {value!r}: not pressing Return"
        w.rc("key", "c=ReturnKey")
    t0 = time.time()
    last = None
    settled_turns = 0
    for turn in range(3000):
        s, p = snap(w)
        key = (s["ph"], s["rb"], s["bs"], s["bs_line"])
        if key != last:
            states.append((round(time.time() - t0, 2), s))
            last = key
        rc, st = w.rc("settled")
        busy = "checking exact" in p or '"building"' in p or "updating" in p
        if want and want not in p:
            busy = True
        if '"settled":true' in st and not busy:
            settled_turns += 1
            if settled_turns >= 8:
                break
        else:
            settled_turns = 0
        time.sleep(0.1)
    w.grab(os.path.join(w.dir, "settled.png"))
    open(os.path.join(w.dir, "settled.props.txt"), "w").write(w.props())
finally:
    w.quit()
for t, s in states:
    print(f"  t={t:6.2f} ph={s['ph']} rb={s['rb']} bs={s['bs']} :: {(s['bs_line'] or '').strip()[:160]}")
ys = [s["ph"][1] for _, s in states if s["ph"]]
print(f"RESULT {tree} {tag}: position heading y sequence {ys}; distinct after first: {len(set(ys))}")
