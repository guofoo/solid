# Review X2: this round's repairs put back, each alone, in the private copy at 06c5402a.
import subprocess, os, time, sys
from pathlib import Path
SRC = Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewQ/mut/solid')
OUT = Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/mutations2'); OUT.mkdir(exist_ok=True)
def edit(path, old, new):
    p = SRC/path; s = p.read_text(); assert s.count(old) == 1, (path, old, s.count(old)); p.write_text(s.replace(old, new))
def revert_commit(c):  # take a commit's change out, keep the rest
    r = subprocess.run(['git', '-C', '/Users/edwardtan/git/solid-new/.worktrees/reviewA', 'diff', f'{c}', f'{c}^', '--', 'crates'], capture_output=True, text=True).stdout
    a = subprocess.run(['git', 'apply', '-3', '-'], cwd=SRC, input=r, capture_output=True, text=True)
    assert a.returncode == 0, a.stderr
FAULTS = {
  'default-y': [('app/src/patterns.rs', "        let world = if tool == PatternTool::Linear { Some(WorldPattern::Linear) } else { world };",
                 "        let world = if tool == PatternTool::Linear { Some(WorldPattern::Linear) } else { world };\n        let world = if tool == PatternTool::Circular { Some(world.unwrap_or(WorldPattern::Circular(Axis::Y))) } else { world }; // FAULT")],
  'f1-own-axis': [('crates/engine/src/repeat.rs', "        if saw_wall && same {", "        if false && saw_wall && same { // FAULT")],
  'straight-out': [('crates/engine/src/repeat.rs', "                Some((self.edge_info.get(i as usize)?.middle, self.straight_edges.get(i as usize).copied().flatten()?))",
                    "                { let _ = &self.straight_edges; None } // FAULT")],
  'f5-words': [('app/src/patterns.rs', 'return Err(format!("Pick one round face or edge for the axis. {question}"));', 'let _ = question; return Err("Pick one part to set the plane or direction".into()); // FAULT')],
  'f3-stage-out': [('app/src/visit/tests.rs', "        Tool::Mirror | Tool::Circular => &[Nothing, FirstPick, Question],\n        Tool::Linear | Tool::Rib",
                    "        Tool::Mirror => &[Nothing, FirstPick, Question],\n        Tool::Circular | Tool::Linear | Tool::Rib")],
  'b95e7ec4-out': 'b95e7ec4',
  'print-kinds': [('app/src/patterns/tests/circular_axis/reference_kinds.rs', 'assert!((built.volume - hand).abs() < 0.001, "{kind:?}: {} vs {hand}", built.volume);',
                   'panic!("KINDVOL {kind:?} built {} hand {hand}", built.volume);')],
}
FILTER = {'default-y': ['circular_axis'], 'f1-own-axis': ['patterns::', 'commands::picking'], 'straight-out': ['patterns::', 'commands::picking'],
          'f5-words': ['patterns::', 'commands::picking', 'visit::'], 'f3-stage-out': ['visit::'], 'b95e7ec4-out': ['circular_axis'], 'print-kinds': ['reference_kinds']}
def run(name):
    subprocess.run(['git', 'checkout', '-q', '--', '.'], cwd=SRC, check=True)
    f = FAULTS[name]
    if isinstance(f, str): revert_commit(f)
    else:
        for path, old, new in f: edit(path, old, new)
    env = dict(os.environ, CARGO_BUILD_JOBS='6'); log = OUT/f'{name}.log'
    with log.open('w') as fh:
        fh.write(subprocess.run(['git', 'diff'], cwd=SRC, capture_output=True, text=True).stdout)
        b = subprocess.run(['cargo', 'test', '--release', '--offline', '-p', 'solid', '--bin', 'solid', '--no-run'], cwd=SRC, env=env, stdout=fh, stderr=subprocess.STDOUT)
        fh.write(f'\nBUILD exit={b.returncode}\n'); fh.flush()
        if b.returncode == 0:
            t0 = time.time()
            r = subprocess.run(['cargo', 'test', '--release', '--offline', '-p', 'solid', '--bin', 'solid', '--no-fail-fast', '--', '--test-threads=6'] + FILTER[name], cwd=SRC, env=env, stdout=fh, stderr=subprocess.STDOUT)
            fh.write(f'\nTEST exit={r.returncode} wall={time.time()-t0:.0f}s\n')
    subprocess.run(['git', 'checkout', '-q', '--', '.'], cwd=SRC, check=True)
    subprocess.run(['git', 'clean', '-qfd', '--', 'app', 'crates'], cwd=SRC, check=True)
for n in sys.argv[1:] or list(FAULTS): run(n); print('done', n, flush=True)
