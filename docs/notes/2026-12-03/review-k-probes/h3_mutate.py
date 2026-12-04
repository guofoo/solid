import subprocess, re, sys, os
W='/Users/edwardtan/git/solid-new/.worktrees/reviewB'
B=W+'/crates/engine/src/bindings.rs'; H=W+'/crates/engine/src/hole_copies.rs'
muts = [
 ('F1 a copy in a void fails the whole row', B, "        if removes == Some(false) {\n            let (kind, reason) = crate::hole_copies::describe(&mesh, begin, drill, radius, off);",
  "        if removes == Some(false) {\n            return Err(BuildError::about_feature(&label, \"a copy removes nothing\"));\n            #[allow(unreachable_code)]\n            let (kind, reason) = crate::hole_copies::describe(&mesh, begin, drill, radius, off);"),
 ('F2 a copy that would cut is left out (every copy off its face)', B, "        let removes = if off { Some(false) } else if", "        let removes = if off || !on_face { Some(false) } else if"),
 ('F3 a copy with nothing to cut counted as cut', B, "        if removes == Some(false) {\n            let (kind, reason) = crate::hole_copies::describe(&mesh, begin, drill, radius, off);",
  "        if false {\n            let (kind, reason) = crate::hole_copies::describe(&mesh, begin, drill, radius, off);"),
 ('F4 a step taken for the seed face (plane within 1 mm)', H, "        && dot(sub(hit.point, seed.point), seed.normal).abs() <= 1e-9 * scale", "        && dot(sub(hit.point, seed.point), seed.normal).abs() <= 1.0"),
 ('F5 the seed face taken for a step (never the seed face)', H, "    dot(seed.normal, hit.normal) >= 1. - 1e-12\n", "    false && dot(seed.normal, hit.normal) >= 1. - 1e-12\n"),
]
for name, path, old, new in muts:
    t = open(path).read()
    if t.count(old) != 1:
        print(f'MUT {name}: pattern found {t.count(old)} times; not run', flush=True); continue
    open(path, 'w').write(t.replace(old, new))
    try:
        r = subprocess.run(['cargo', 'test', '--release', '--offline', '-p', 'solid-model', '--test', 'hole_copies', '--no-fail-fast'], cwd=W, capture_output=True, text=True, env=dict(os.environ, CARGO_BUILD_JOBS='4'))
        out = r.stdout + r.stderr
        res = re.findall(r'test result: .*', out)
        cells = re.findall(r'(\d+) of (\d+) cells', out)
        failed = re.findall(r'test (\S+) \.\.\. FAILED', out)
        err = re.findall(r'^error(\[E\d+\])?: .*', out, re.M)[:2]
        print(f'MUT {name}: {res} cells {cells} failed tests {failed} {err}', flush=True)
    finally:
        subprocess.run(['git', 'checkout', '--', path], cwd=W)
