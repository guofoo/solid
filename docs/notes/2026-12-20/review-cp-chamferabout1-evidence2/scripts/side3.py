# Review CP second read: item 3 documents (silent band, large parts, far parts).
import sys, json, pathlib, importlib.util
spec = importlib.util.spec_from_file_location('docs', '/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cp/scripts/docs.py')
sys.argv = ['docs.py', 'concave', '/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cp/work/_unused']
docs = importlib.util.module_from_spec(spec); spec.loader.exec_module(docs)
Doc, write = docs.Doc, docs.write
out = pathlib.Path('/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cp/second/work/side3'); out.mkdir(parents=True, exist_ok=True)
def box(L, c, tool, s, name):
    d = Doc(); b = d.box(L, L, L, c)
    getattr(d, tool)(b, s, [[c[0], c[1] + L / 2, c[2] + L / 2]]); write(out, name, d)
def ball(R, off, tool, s, name):
    d = Doc()
    sp = d.add("Sphere 1", {"shape": {"type": "sphere", "radius": R}}, off)
    bx = d.box(3 * R, 3 * R, 3 * R, (off[0], off[1] + 1.5 * R, off[2]))
    cut = d.add("Cut 1", {"combine": {"mode": "cut", "inputs": [sp, bx]}})
    getattr(d, tool)(cut, s, [[off[0] + R, off[1], off[2]]]); write(out, name, d)
for tool in ('chamfer', 'fillet'):
    # (a) silent band on a 20 mm body and on a 100,000 mm body
    for s in (1e-8, 5e-9, 1e-9, 1e-10):
        box(20, (10, 10, 10), tool, s, 'a_box20_%s%g' % (tool, s))
    for s in (1e-5, 2e-5, 1e-6):
        box(100000, (50000, 50000, 50000), tool, s, 'a_box1e5_%s%g' % (tool, s))
    for s in (1e-9, 1e-10):
        ball(10, (0, 0, 0), tool, s, 'a_ball10_%s%g' % (tool, s))
    for s in (1e-5, 2e-5):
        ball(100000, (0, 0, 0), tool, s, 'a_ball1e5_%s%g' % (tool, s))
    # (b) large parts with ordinary small finishes
    for s in (0.01, 0.05, 0.001):
        box(2000, (1000, 1000, 1000), tool, s, 'b_box2000_%s%g' % (tool, s))
        box(100000, (50000, 50000, 50000), tool, s, 'b_box1e5_%s%g' % (tool, s))
        ball(1000, (0, 0, 0), tool, s, 'b_ball1000_%s%g' % (tool, s))
        ball(100000, (0, 0, 0), tool, s, 'b_ball1e5_%s%g' % (tool, s))
        # (c) far from the origin
        box(20, (50000, 10, 10), tool, s, 'c_box20at5e4_%s%g' % (tool, s))
        ball(10, (50000, 0, 0), tool, s, 'c_ball10at5e4_%s%g' % (tool, s))
        ball(10, (0, 0, 0), tool, s, 'c_ball10at0_%s%g' % (tool, s))
print(len(list(out.iterdir())))
