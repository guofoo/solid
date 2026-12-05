# Review P: the source guard (tests::sources -> selection_fields::check). Each probe appends a few
# lines to a file of the window, runs the already-built test binary on the guard's test alone (the
# guard reads the source text at run time, so no rebuild is needed), records pass or fail, and puts
# the file back with git. The probe lines are not compiled: the compiler's own verdict is stated
# separately in the report.
import subprocess, sys, pathlib
WT = pathlib.Path('/Users/edwardtan/git/solid-new/.worktrees/v016')
BIN = sys.argv[1]
TEST = 'tests::sources::the_walk_reads_every_folder_of_tests'
P = {
 'F1 .selection in state.rs': ('app/src/state.rs', "\nimpl State { fn zz_p(&self) -> usize { self.chosen.selection.len() } }\n"),
 'F2 .picks in parts.rs': ('app/src/parts.rs', "\nimpl State { fn zz_p(&self) -> usize { self.chosen.picks.len() } }\n"),
 'F3 .headings in combine.rs': ('app/src/combine.rs', "\nimpl State { fn zz_p(&self) -> usize { self.chosen.headings.len() } }\n"),
 'F4 .part_owners in features.rs': ('app/src/features.rs', "\nimpl State { fn zz_p(&self) -> usize { self.chosen.part_owners.len() } }\n"),
 'F5 .selection in a test file': ('app/src/visit/tests.rs', "\nfn zz_p(s: &crate::State) -> usize { s.chosen.selection.len() }\n"),
 'S1 destructuring let Selection { selection, .. }': ('app/src/state.rs', "\nimpl State { fn zz_p(&self) -> usize { let crate::selection::Selection { selection, .. } = &self.chosen; selection.len() } }\n"),
 'S1b destructuring let State { chosen: Selection { picks, .. }, .. }': ('app/src/state.rs', "\nimpl State { fn zz_p(&self) -> usize { let State { chosen: crate::selection::Selection { picks, .. }, .. } = self; picks.len() } }\n"),
 'S2 a method outside the module handing out &mut Vec': ('app/src/state.rs', "\nimpl State { pub(crate) fn zz_rows(&mut self) -> &mut Vec<ItemId> { self.chosen.rows_mut() } }\n"),
 'S3 a pub(crate) accessor in selection.rs returning the raw vector': ('app/src/selection.rs', "\nimpl Selection { pub(crate) fn zz_raw(&mut self) -> &mut Vec<ItemId> { &mut self.selection } }\n"),
 'S4 chosen read directly, past inputs()': ('app/src/state.rs', "\nimpl State { fn zz_p(&self) -> usize { self.chosen.rows().len() } }\n"),
 'S5 struct literal Selection { selection: .. }': ('app/src/state.rs', "\nfn zz_p() -> crate::selection::Selection { crate::selection::Selection { selection: Vec::new(), ..Default::default() } }\n"),
 'S6 raw identifier .r#selection': ('app/src/state.rs', "\nimpl State { fn zz_p(&self) -> usize { self.chosen.r#selection.len() } }\n"),
}
for name, (rel, text) in P.items():
    if len(sys.argv) > 2 and not any(a in name for a in sys.argv[2:]): continue
    path = WT/rel; orig = path.read_text()
    try:
        path.write_text(orig + text)
        r = subprocess.run([BIN, TEST, '--exact', '--test-threads=1'], capture_output=True, text=True, cwd=WT/'app')
        msg = [l for l in (r.stdout + r.stderr).splitlines() if 'outside selection.rs' in l][:1]
        print(f"{name}: {'GUARD FAILS (caught)' if r.returncode else 'guard passes (slips past)'} {msg}", flush=True)
    finally:
        path.write_text(orig)
st = subprocess.run(['git', 'status', '--short'], cwd=WT, capture_output=True, text=True).stdout
print('worktree after:', repr(st))
