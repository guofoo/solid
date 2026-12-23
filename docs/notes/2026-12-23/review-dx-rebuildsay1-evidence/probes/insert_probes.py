#!/usr/bin/env python3
"""Review DX: put the three probe tests and the count of rebuild_width_now's calls into the trial.
Restored with: git checkout -- app/src/readouts.rs app/src/mass_properties/settle.rs app/src/tests/new_features.rs
"""
import os

TRIAL = "/Users/edwardtan/git/solid-new/.worktrees/new/reviewQm"
P = "/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dx/probes"


def edit(rel, old, new):
    path = os.path.join(TRIAL, rel)
    text = open(path).read()
    assert text.count(old) == 1, (rel, old[:60], text.count(old))
    open(path, "w").write(text.replace(old, new))


def append(rel, extra):
    path = os.path.join(TRIAL, rel)
    open(path, "a").write(extra)


edit("app/src/readouts.rs",
     "    fn rebuild_width_now(&self, cx: &mut Cx) -> f64 {\n        if self.rebuild_width > 0.0 {\n            return self.rebuild_width;\n        }\n",
     "    fn rebuild_width_now(&self, cx: &mut Cx) -> f64 {\n        #[cfg(test)]\n        DX_CALLS.with(|c| { let (a, s) = c.get(); c.set((a + 1, s)); });\n        if self.rebuild_width > 0.0 {\n            return self.rebuild_width;\n        }\n        #[cfg(test)]\n        DX_CALLS.with(|c| { let (a, s) = c.get(); c.set((a, s + 1)); });\n")
edit("app/src/readouts.rs",
     "#[derive(Default, Clone, Copy)]\nstruct Hold {",
     "#[cfg(test)]\nthread_local! { pub(crate) static DX_CALLS: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) }; }\n\n#[derive(Default, Clone, Copy)]\nstruct Hold {")
append("app/src/mass_properties/settle.rs", open(os.path.join(P, "probe_width.rs")).read())
append("app/src/mass_properties/settle.rs", open(os.path.join(P, "probe_table.rs")).read())
append("app/src/tests/new_features.rs", open(os.path.join(P, "probe_button.rs")).read())
print("inserted")
