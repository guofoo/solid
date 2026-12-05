# Review X step 7: the repairs put back, each alone, in the private copy at e26b9aa9; and the new
# stage taken out of the tables' list (do the counts fall?).
import subprocess, os, time, sys
from pathlib import Path
SRC = Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewQ/mut/solid')
OUT = Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewX/mutations')
def edit(path, old, new):
    p = SRC/path; s = p.read_text(); assert s.count(old) == 1, (path, old, s.count(old)); p.write_text(s.replace(old, new))
FAULTS = {
  # The repair: no axis given -> about Y at once, as on main.
  'default-y': [('app/src/patterns.rs', "        let world = if tool == PatternTool::Linear { Some(WorldPattern::Linear) } else { world };",
                 "        let world = if tool == PatternTool::Linear { Some(WorldPattern::Linear) } else { world };\n        let world = if tool == PatternTool::Circular { Some(world.unwrap_or(WorldPattern::Circular(Axis::Y))) } else { world }; // FAULT")],
  # e26b9aa9, repair 1: the axis editable while a later feature is rolled back.
  'rollback': [('app/src/commands/repair.rs', "if (self.rollback.is_none() || self.rollback_body() == Some(id)) && matches!", "if self.rollback.is_none() && matches!"),
               ('app/src/state.rs', "        let item = self.doc.item(id)?;\n        // A healthy circular pattern shows its seed only during an explicit axis edit.",
                "        if self.rollback.is_some() { return None; }\n        let item = self.doc.item(id)?;\n        // A healthy circular pattern shows its seed only during an explicit axis edit.")],
  # e26b9aa9, repair 2: the Axis field follows a renamed face.
  'rename': [('app/src/sketch_ui.rs', "            fields[0].1 = format!(\"the axis of {}\", doc.pick_description(name));", "            let _ = (name, doc); // FAULT")],
  # The new stage out of the tables' list.
  'stage-out': [('app/src/visit/tests.rs', "        Tool::Mirror | Tool::Circular => &[Nothing, FirstPick, Question],\n        Tool::Linear | Tool::Rib",
                 "        Tool::Mirror => &[Nothing, FirstPick, Question],\n        Tool::Circular | Tool::Linear | Tool::Rib")],
  # Escape no longer ends the axis wait (only Mirror's), as a check of the exit table.
  'escape': [('app/src/main.rs', "if key.key_code == KeyCode::Escape && self.s.pattern_waiting() {", "if key.key_code == KeyCode::Escape && self.s.mirror_waiting() {")],
}
FAULTS['base'] = []
FAULTS['escape2'] = FAULTS['escape']
FILTER = {'base': ['visit::', '--nocapture'], 'default-y': [], 'rollback': ['patterns::'], 'rename': ['patterns::'], 'stage-out': ['visit::', '--nocapture'], 'escape': ['visit::'], 'escape2': ['circular_axis', 'question_escape']}
def run(name):
    subprocess.run(['git', 'checkout', '-q', '--', '.'], cwd=SRC, check=True)
    for path, old, new in FAULTS[name]: edit(path, old, new)
    env = dict(os.environ, CARGO_BUILD_JOBS='6'); log = OUT/f'{name}.log'
    with log.open('w') as f:
        f.write(subprocess.run(['git', 'diff'], cwd=SRC, capture_output=True, text=True).stdout)
        b = subprocess.run(['cargo', 'test', '--release', '--offline', '-p', 'solid', '--bin', 'solid', '--no-run'], cwd=SRC, env=env, stdout=f, stderr=subprocess.STDOUT)
        f.write(f'\nBUILD exit={b.returncode}\n'); f.flush()
        if b.returncode: return
        t0 = time.time(); filt = FILTER.get(name) or []
        r = subprocess.run(['cargo', 'test', '--release', '--offline', '-p', 'solid', '--bin', 'solid', '--no-fail-fast', '--', '--test-threads=8'] + filt, cwd=SRC, env=env, stdout=f, stderr=subprocess.STDOUT)
        f.write(f'\nTEST exit={r.returncode} wall={time.time()-t0:.0f}s\n')
    subprocess.run(['git', 'checkout', '-q', '--', '.'], cwd=SRC, check=True)
for n in sys.argv[1:] or list(FAULTS): run(n); print('done', n, flush=True)
subprocess.run(['git', 'checkout', '-q', '--', '.'], cwd=SRC, check=True)
