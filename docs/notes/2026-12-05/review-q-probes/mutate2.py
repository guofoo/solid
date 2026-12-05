# Review Q replay step 4: the engineer's faults put back, each alone, in the private copy at 440c47eb.
import subprocess, os, time
from pathlib import Path
SRC = Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewQ/mut/solid')
OUT = Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewQ/mutations-replay'); OUT.mkdir(exist_ok=True)
def edit(path, old, new):
    p = SRC/path; s = p.read_text(); assert s.count(old) == 1, (path, old, s.count(old)); p.write_text(s.replace(old, new))
FAULTS = {
  'f1-command': [('app/src/tree_menu/operation.rs', "            Self::Other | Self::PickOther(_) | Self::MirrorOn(..)", "            Self::MirrorOn(..)"),
                 ('app/src/tree_menu/operation.rs', "            Self::Run(_) | Self::OnRow(..) |", "            Self::Other | Self::PickOther(_) | Self::Run(_) | Self::OnRow(..) |")],
  'f3-silent': [('app/src/panel_text.rs', "if text != shown) { self.end_visit(cx); }", "if text != shown) { if self.s.visit.is_some() { self.complete_visit(cx); } }")],
  'end-selection': [('app/src/visit.rs', "        self.s.visit = None;\n        if self.s.pending_feature_name().is_none() { self.s.pick_intent += 1; }",
                     "        self.s.visit = None;\n        self.s.select_result(Vec::new()); // FAULT\n        if self.s.pending_feature_name().is_none() { self.s.pick_intent += 1; }")],
  'private-read': [('app/src/commands.rs', "    pub(crate) fn command(&mut self, cx: &mut Cx, command: Command) -> bool {",
                    "    #[allow(dead_code)]\n    fn fault_peek(v: &crate::selection::Visit) -> usize { let crate::selection::Visit { operands, .. } = v; operands.rows().len() }\n\n    pub(crate) fn command(&mut self, cx: &mut Cx, command: Command) -> bool {")],
  'unit-setter': [('app/src/selection/operands.rs', "    pub(crate) fn select_result(&mut self, rows: Vec<ItemId>) {",
                   "    #[allow(dead_code)]\n    pub(crate) fn fault_keep(&mut self) { if let Some(v) = &self.visit { self.chosen = v.operands.clone(); } }\n\n    pub(crate) fn select_result(&mut self, rows: Vec<ItemId>) {")],
}
FILTER = {'private-read': None, 'unit-setter': ['tests::sources']}
def run(name):
    subprocess.run(['git', 'checkout', '-q', '--', '.'], cwd=SRC, check=True)
    for path, old, new in FAULTS[name]: edit(path, old, new)
    env = dict(os.environ, CARGO_BUILD_JOBS='6'); log = OUT/f'{name}.log'
    with log.open('w') as f:
        f.write(subprocess.run(['git', 'diff'], cwd=SRC, capture_output=True, text=True).stdout)
        b = subprocess.run(['cargo', 'test', '--release', '--offline', '-p', 'solid', '--bin', 'solid', '--no-run'], cwd=SRC, env=env, stdout=f, stderr=subprocess.STDOUT)
        f.write(f'\nBUILD exit={b.returncode}\n'); f.flush()
        if b.returncode or name == 'private-read': return
        t0 = time.time(); filt = FILTER.get(name) or []
        r = subprocess.run(['cargo', 'test', '--release', '--offline', '-p', 'solid', '--bin', 'solid', '--no-fail-fast', '--', '--test-threads=8'] + filt, cwd=SRC, env=env, stdout=f, stderr=subprocess.STDOUT)
        f.write(f'\nTEST exit={r.returncode} wall={time.time()-t0:.0f}s\n')
    subprocess.run(['git', 'checkout', '-q', '--', '.'], cwd=SRC, check=True)
import sys
for n in sys.argv[1:] or ['private-read', 'unit-setter', 'f1-command', 'f3-silent', 'end-selection']: run(n)
subprocess.run(['git', 'checkout', '-q', '--', '.'], cwd=SRC, check=True)
print('done', flush=True)
