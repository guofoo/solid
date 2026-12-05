# Review M (hole3): five faults put back by hand, one at a time, in a copy of the branch (scratch b/src),
# each run against the model's hole tests, then reverted.
import subprocess, sys, re, shutil, time, os
B = '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/b/src'
OUT = '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/h3'
BIND = B + '/crates/engine/src/bindings.rs'; HC = B + '/crates/engine/src/hole_copies.rs'
M = {
 'void-fails-row': (BIND, """        if removes == Some(false) {
            let (kind, reason) = if off""", """        if removes == Some(false) && !off { return Err(BuildError::about_feature(&label, "MUTANT: a copy in a void")); }
        if removes == Some(false) {
            let (kind, reason) = if off"""),
 'cutting-copy-left-out': (BIND, "        if removes == Some(false) {\n            let (kind, reason) = if off", "        if removes.is_some() {\n            let (kind, reason) = if off"),
 'nothing-counted-cut': (BIND, "        if removes == Some(false) {\n            let (kind, reason) = if off", "        if removes == Some(false) && off {\n            let (kind, reason) = if off"),
 'coinciding-counted': (HC, "    let along = dot(earlier.drill, later.drill);\n    if along.abs() < 1. - 1e-12 { return false; }", "    let along = dot(earlier.drill, later.drill);\n    if along.abs() < 2. { return false; }"),
 'no-void-words': (BIND, """                        Some(false) => said(Landing::InOpening { wall: crate::hole_copies::wall_around(&mesh, begin, drill, radius), measured: true }),
                        _ => said(Landing::NoGap),""", """                        Some(false) => said(Landing::NoGap),
                        _ => said(Landing::NoGap),"""),
}
tests = ['hole_copies', 'patterns', 'review_h_grid', 'sketch_holes', 'holes_from_planes']
for name in sys.argv[1:] or list(M):
    path, old, new = M[name]
    src = open(path).read(); assert src.count(old) == 1, name
    open(path, 'w').write(src.replace(old, new))
    try:
        t = time.time()
        args = ['cargo', 'test', '--release', '--offline', '-p', 'solid-model'] + sum([['--test', x] for x in tests], []) + ['--no-fail-fast']
        r = subprocess.run(args, cwd=B, capture_output=True, text=True, env={**os.environ, 'CARGO_BUILD_JOBS': '4'})
        open(f'{OUT}/mut-{name}.log', 'w').write(r.stdout + r.stderr)
        failed = re.findall(r'^test (\S+) \.\.\. FAILED', r.stdout, re.M)
        cells = re.findall(r'(\d+ of \d+[^\n]{0,60})', r.stdout)
        print(f'MUT {name}: exit {r.returncode}, {len(failed)} tests failed: {failed}; {int(time.time()-t)} s', flush=True)
        for c in cells[:8]: print('   ', c, flush=True)
    finally:
        open(path, 'w').write(src)
