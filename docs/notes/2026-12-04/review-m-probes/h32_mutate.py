# Review M (hole3, second round): three faults put back by hand in a copy of the branch (b2/src), one at a time.
import subprocess, sys, re, time, os
R = '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM'; B = R + '/b2/src'; OUT = R + '/h32'
BIND = B + '/crates/engine/src/bindings.rs'; HC = B + '/crates/engine/src/hole_copies.rs'
old_inside = open(R + '/probes/old_inside_cut.rs').read()
M = {
 'old-inside-cut': [(HC, "pub(crate) fn same_cut(", old_inside + "\npub(crate) fn same_cut("),
                    (BIND, "cuts.iter().find(|(_, e, _)| crate::hole_copies::same_cut(*e, this))", "cuts.iter().find(|(_, e, _)| crate::hole_copies::inside_cut(seated, *e, this))"),
                    (BIND, "if near.is_empty() { (None, false) } else {", "if true || near.is_empty() { (None, false) } else {")],
 'same-cut-any-on-axis': [(HC, """    dot(earlier.drill, later.drill) >= 1. - 1e-12
        && dot(sub(later.from, earlier.from), sub(later.from, earlier.from)).sqrt() <= SAME_CUT
        && reach(later.length) <= reach(earlier.length) + SAME_CUT""", """    let _ = reach; let o = sub(later.from, earlier.from); let t = dot(o, earlier.drill);
    let across: P3 = std::array::from_fn(|i| o[i] - t * earlier.drill[i]);
    dot(earlier.drill, later.drill).abs() >= 1. - 1e-12 && dot(across, across).sqrt() <= SAME_CUT""")],
 'boxes-always-apart': [(BIND, "crate::combination::boxes_meet(*b, this_box, 1e-9)", "{ let _ = (b, this_box); false }")],
}
tests = ['hole_copies', 'patterns', 'review_h_grid', 'sketch_holes', 'holes_from_planes', 'zzm_h3_r2']
for name in sys.argv[1:] or list(M):
    saved = {}
    for path, old, new in M[name]:
        src = saved.get(path) or open(path).read(); saved.setdefault(path, src)
        cur = open(path).read(); assert cur.count(old) == 1, (name, old[:50]); open(path, 'w').write(cur.replace(old, new))
    try:
        t = time.time()
        args = ['cargo', 'test', '--release', '--offline', '-p', 'solid-model'] + sum([['--test', x] for x in tests], []) + ['--no-fail-fast', '--', '--nocapture']
        r = subprocess.run(args, cwd=B, capture_output=True, text=True, env={**os.environ, 'CARGO_BUILD_JOBS': '4'})
        open(f'{OUT}/mut-{name}.log', 'w').write(r.stdout + r.stderr)
        failed = re.findall(r'^test (\S+) \.\.\. FAILED', r.stdout, re.M)
        cells = re.findall(r'(\d+ of \d+ cells)', r.stdout)
        errs = re.findall(r'^error.*', r.stderr, re.M)[:3]
        print(f'MUT {name}: exit {r.returncode}, {len(failed)} tests failed: {failed}; cells {cells}; {int(time.time()-t)} s {errs}', flush=True)
        for l in re.findall(r'^CASE (?:T1|T4|O1 |X copy|S sliver)[^\n]{0,160}', r.stdout, re.M): print('   ', l, flush=True)
    finally:
        for path, src in saved.items(): open(path, 'w').write(src)
