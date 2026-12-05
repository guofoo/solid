# Review Q part 2: put back four faults, one at a time, in the copy under the scratch folder;
# build its test binary and run the app's unit tests; record what fails. Reverted after each.
import subprocess, sys, os, re, time
from pathlib import Path
SRC = Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewQ/mut/solid')
OUT = Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewQ/mutations'); OUT.mkdir(exist_ok=True)

def edit(path, old, new, count=1):
    p = SRC/path; s = p.read_text(); assert s.count(old) == count, (path, old, s.count(old)); p.write_text(s.replace(old, new))

FAULTS = {
  # 1. a tool's click writes the selection (Plane)
  'plane': [('app/src/planes.rs', "        let picked = self.s.take_tool_part(Some(hit), additive);\n",
             "        let picked = self.s.take_tool_part(Some(hit), additive);\n        let _ = self.s.select_part(Some(hit), additive); // FAULT\n")],
  # 2. an exit writes the picks back (Escape)
  'escape': [('app/src/selection/operands.rs', "    pub(crate) fn clear_selection_topology(&mut self) { self.chosen.clear_topology(); }\n",
              "    pub(crate) fn clear_selection_topology(&mut self) { self.chosen.clear_topology(); }\n"
              "    pub(crate) fn fault_operands(&self) -> Option<Selection> { self.visit.as_ref().map(|v| v.operands.clone()) }\n"
              "    pub(crate) fn fault_write(&mut self, s: Selection) { self.chosen = s; }\n"),
             ('app/src/commands.rs', "    pub(crate) fn command(&mut self, cx: &mut Cx, command: Command) -> bool {\n",
              "    pub(crate) fn command(&mut self, cx: &mut Cx, command: Command) -> bool {\n"
              "        let fault = matches!(command, Command::Pick(None, false)).then(|| self.s.fault_operands()).flatten();\n"
              "        let handled = self.command_inner(cx, command);\n"
              "        if let Some(s) = fault { self.s.fault_write(s); self.refresh_selection_panels(cx); }\n"
              "        handled\n    }\n\n"
              "    fn command_inner(&mut self, cx: &mut Cx, command: Command) -> bool {\n")],
  # 2b. an Escape that ends the visit writes the picked rows back as the selection (public API only)
  'escape2': [('app/src/main.rs', "    fn dispatch_window_event(&mut self, cx: &mut Cx, event: &Event) {\n",
              "    fn dispatch_window_event(&mut self, cx: &mut Cx, event: &Event) {\n"
              "        let fault = matches!(event, Event::KeyDown(k) if k.key_code == KeyCode::Escape) && self.s.visit.is_some();\n"
              "        let rows = self.s.inputs().rows().to_vec();\n"
              "        self.dispatch_inner(cx, event);\n"
              "        if fault && self.s.visit.is_none() && !rows.is_empty() { self.s.select_result(rows); self.refresh_selection_panels(cx); }\n"
              "    }\n\n"
              "    fn dispatch_inner(&mut self, cx: &mut Cx, event: &Event) {\n")],
  # 2c. the same through a new setter in the selection module (unit result): does the guard see it?
  'escape3': [('app/src/selection/operands.rs', "    pub(crate) fn select_result(&mut self, rows: Vec<ItemId>) {\n",
              "    pub(crate) fn fault_keep(&mut self) { if let Some(v) = &self.visit { self.chosen = v.operands.clone(); } }\n\n"
              "    pub(crate) fn select_result(&mut self, rows: Vec<ItemId>) {\n"),
              ('app/src/main.rs', "    fn dispatch_window_event(&mut self, cx: &mut Cx, event: &Event) {\n",
              "    fn dispatch_window_event(&mut self, cx: &mut Cx, event: &Event) {\n"
              "        if matches!(event, Event::KeyDown(k) if k.key_code == KeyCode::Escape) { self.s.fault_keep(); }\n")],
  # guard probe: the operands member made pub(crate) and read by destructuring outside the module
  'guard': [('app/src/selection/operands.rs', "    pub(super) operands: Selection,\n", "    pub(crate) operands: Selection,\n"),
            ('app/src/commands.rs', "    pub(crate) fn command(&mut self, cx: &mut Cx, command: Command) -> bool {\n",
             "    #[allow(dead_code)]\n    fn fault_peek(v: &crate::selection::Visit) -> usize { let crate::selection::Visit { operands, .. } = v; operands.rows().len() }\n\n"
             "    pub(crate) fn command(&mut self, cx: &mut Cx, command: Command) -> bool {\n")],
  # 3. Delete does not ask when it removes more than the status names (a Boolean's tool)
  'boolean': [('crates/model/src/document/delete_plan.rs',
               "    pub fn asks(&self) -> bool { !self.built_on.is_empty() || !self.with.is_empty() }",
               "    pub fn asks(&self) -> bool { !self.built_on.is_empty() }")],
  # 4. a menu's command is taken as the open tool's pick
  'menu': [('app/src/tree_menu.rs', "        if matches!(target, Target::Row(..) | Target::ViewBody(_) | Target::Part(_)) { self.end_visit(cx); }\n", "")],
}

def run(name):
    subprocess.run(['git', 'checkout', '-q', '--', '.'], cwd=SRC, check=True)
    for path, old, new in FAULTS[name]: edit(path, old, new)
    env = dict(os.environ, CARGO_BUILD_JOBS='6')
    log = OUT/f'{name}.log'
    with log.open('w') as f:
        f.write(subprocess.run(['git', 'diff', '--stat'], cwd=SRC, capture_output=True, text=True).stdout)
        b = subprocess.run(['cargo', 'test', '--release', '--offline', '-p', 'solid', '--no-run'], cwd=SRC, env=env, stdout=f, stderr=subprocess.STDOUT)
        f.write(f'\nBUILD exit={b.returncode}\n'); f.flush()
        if b.returncode: return
        t0 = time.time()
        filt = ['tests::sources'] if name == 'guard' else []
        r = subprocess.run(['cargo', 'test', '--release', '--offline', '-p', 'solid', '--bin', 'solid', '--no-fail-fast', '--', '--test-threads=8'] + filt,
                           cwd=SRC, env=env, stdout=f, stderr=subprocess.STDOUT)
        f.write(f'\nTEST exit={r.returncode} wall={time.time()-t0:.0f}s\n')
    subprocess.run(['git', 'checkout', '-q', '--', '.'], cwd=SRC, check=True)

for n in sys.argv[1:] or list(FAULTS): run(n)
print('done', flush=True)
