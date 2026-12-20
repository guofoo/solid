# Review CP second read: dense sizes where the cutter's volume may round to zero.
import sys, json, pathlib, importlib.util
spec = importlib.util.spec_from_file_location('docs', '/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cp/scripts/docs.py')
sys.argv = ['docs.py', 'concave', '/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cp/work/_unused']
docs = importlib.util.module_from_spec(spec); spec.loader.exec_module(docs)
Doc, write = docs.Doc, docs.write
out = pathlib.Path('/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cp/second/work/tiny'); out.mkdir(parents=True, exist_ok=True)
def box(L, c, tool, s, name):
    d = Doc(); b = d.box(L, L, L, c)
    getattr(d, tool)(b, s, [[c[0], c[1] + L / 2, c[2] + L / 2]]); write(out, name, d)
small = (1e-10, 2e-10, 5e-10, 1e-9, 2e-9, 5e-9, 1e-8, 2e-8, 5e-8, 1e-7, 2e-7, 5e-7, 1e-6)
for tool in ('chamfer', 'fillet'):
    for s in small:
        box(20, (10, 10, 10), tool, s, 't_box20_%s%g' % (tool, s))
        d = Doc(); a = docs.circle_sketch(d, "xz", 0, 0, 10.0); bb = docs.rect_sketch(d, "xz", 0, 0, 16.0, 16.0, pos=(0.0, 15.0, 0.0)); cc = docs.rect_sketch(d, "xz", 0, 0, 12.0, 12.0, pos=(0.0, 30.0, 0.0))
        lo = d.add("Loft 1", {"loft": {"sections": [a, bb, cc]}}); getattr(d, tool)(lo, s, [[6.0, 30.0, 0.0]]); write(out, 't_loft_%s%g' % (tool, s), d)
    for s in (1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 2e-3, 5e-3, 0.01):
        box(20, (50000, 10, 10), tool, s, 't_box20at5e4_%s%g' % (tool, s))
        box(20, (100000, 100000, 100000), tool, s, 't_box20at1e5_%s%g' % (tool, s))
    for s in (1e-6, 5e-6, 1e-5, 2e-5, 5e-5, 1e-4, 1e-3, 2e-3, 5e-3, 0.01):
        box(100000, (50000, 50000, 50000), tool, s, 't_box1e5_%s%g' % (tool, s))
print(len(list(out.iterdir())))
