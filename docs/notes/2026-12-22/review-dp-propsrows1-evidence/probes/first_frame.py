"""Item 2: the first Rebuild of a session beside a reason of several lines, every presented
frame recorded. Usage: first_frame.py TREE WxH [part] [row] [want]"""
import os, sys, threading, subprocess, json, re, glob
sys.path.insert(0, os.path.dirname(__file__))
from wl import Win, note, decode_png, R

tree, size = sys.argv[1], sys.argv[2]
part = sys.argv[3] if len(sys.argv) > 3 else R + "/notes/propsrows1-evidence/win/first-rebuild.solid.unchecked"
row = sys.argv[4] if len(sys.argv) > 4 else "Shell 1"
want = sys.argv[5] if len(sys.argv) > 5 else "elapsed time limit"
sw, sh = map(int, size.split("x"))
tag = f"ff-{os.path.basename(part).split('.')[0]}-{size}"
w = Win(tree, tag, part, extra_env={"SOLID_TEST_HANG_SECONDS": "1"}, name="first-rebuild")
recdir = os.path.join(w.dir, "rec")
res = {}
try:
    w.settle()
    if (sw, sh) != (1320, 820):
        w.resize(sw, sh)
        w.settle()
    def rec():
        r = subprocess.run([w.__class__.__module__ and R + f"/bin/{tree}/solid-remote", str(w.pid), "rec",
                            f"out={recdir}", "seconds=120", "fps=60", "codec=png"],
                           capture_output=True, text=True, timeout=400)
        res["rec"] = (r.returncode, r.stdout.strip()[-400:], r.stderr.strip()[-400:])
    t = threading.Thread(target=rec)
    t.start()
    import time
    for _ in range(40):  # let the recorder attach: wait for its folder
        if os.path.isdir(recdir):
            break
        time.sleep(0.1)
    w.press(row)
    seen = False
    for _ in range(1200):
        p = w.props()
        if want in p:
            seen = True
            break
        time.sleep(0.1)
    w.settle()
    final_props = w.props()
    open(os.path.join(w.dir, "settled.props.txt"), "w").write(final_props)
    w.grab(os.path.join(w.dir, "settled.png"))
    nodes = {}
    for path in ("build_state", "rebuild", "position_heading", "build_state_row", "body_mass", "measure", "mass_note"):
        nodes[path] = w.node_json(path)
    json.dump(nodes, open(os.path.join(w.dir, "settled.nodes.json"), "w"), indent=1)
    t.join()
finally:
    w.quit()
note(f"FF {tree} {size} want_seen={seen} rec={res.get('rec')}")
print(final_props)
