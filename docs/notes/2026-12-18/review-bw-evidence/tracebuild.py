from pathlib import Path
import subprocess, os, shutil, difflib
B = Path('/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bw')
C = B / 'copy'
name = 'app/src/refresh.rs'
f = C / name
original = f.read_text()
head = subprocess.check_output(['git', 'show', '971f7e56:' + name], text=True, cwd='/Users/edwardtan/git/solid-new/.worktrees/new/trialD')
assert original == head
line = '''eprintln!("BW {kind} rev={{}} ids={{:?}} plane={{:?}}",job.revision,job.bodies.iter().map(|p|p.0).collect::<Vec<_>>(),job.bodies.iter().filter_map(|(id,r)|if let solid_engine::Solid::OnPlane(row)=r {{ Some((*id,row.stocks.iter().map(|s|s.owner).collect::<Vec<_>>())) }} else {{None}}).collect::<Vec<_>>());
                '''
t = original
for method, kind in [('worker.submit_with_previous(job,', 'root'), ('worker.submit(job);', 'nested')]:
    assert t.count(method) == 1
    t = t.replace(method, line.format(kind=kind) + method)
(B / 'trace.diff').write_text(''.join(difflib.unified_diff(original.splitlines(True), t.splitlines(True), 'a/' + name, 'b/' + name)))
env = dict(os.environ, CARGO_BUILD_JOBS='4', RUST_TEST_THREADS='4', CARGO_TARGET_DIR=str(C / 'target'))
try:
    f.write_text(t)
    out = B / 'build-trace.txt'
    with out.open('w') as s:
        subprocess.run(['date'], stdout=s)
        r = subprocess.run(['cargo', 'build', '--release', '--offline', '-p', 'solid', '-p', 'solid-remote-client'], cwd=C, env=env, stdout=s, stderr=subprocess.STDOUT)
        print('exit', r.returncode, file=s, flush=True)
        subprocess.run(['date'], stdout=s)
    assert r.returncode == 0
    (B / 'tracebin').mkdir(exist_ok=True)
    for b in ('solid', 'solid-remote'):
        shutil.copy2(C / 'target/release' / b, B / 'tracebin' / b)
finally:
    f.write_text(original)
assert f.read_text() == head
print('restored')
