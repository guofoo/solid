#!/usr/bin/env python3
"""Review DX: the take-outs and steps that need a build. One at a time: `compiled_takeouts.py NAME`
edits the trial; restore with git checkout -- <files> (printed)."""
import os, sys

TRIAL = "/Users/edwardtan/git/solid-new/.worktrees/new/reviewQm"
DENSITY = "                                density_source := PropertyNote{visible: false}\n"
PAD_OLD = """                let pad_x = cx.with_vm(|vm| {
                    let val = inner.script_to_value(vm);
                    let Some(obj) = val.as_object() else {
                        return 0.0;
                    };
                    let pad_val =
                        vm.bx.heap.value(obj, id!(padding).into(), vm.thread().trap.pass());
                    let inset = Inset::script_from_value(vm, pad_val);
                    inset.left + inset.right
                });"""
EDITS = {
    "T1": [("app/src/readouts.rs", PAD_OLD, "                let pad_x = 12.0;")],
    "T2": [("crates/engine/src/approximation.rs",
            "        self.approximation.get().is_some_and(Approximation::worker_failed)\n",
            "        false\n")],
    "T3f-markdown": [("app/src/layout.rs", DENSITY, DENSITY + "                                probe_md := Markdown{visible: false width: Fill}\n")],
    "T3f-outside": [
        ("app/src/readouts.rs",
         "    mod.widgets.ReadoutBoxBase = #(ReadoutBox::register_widget(vm))\n",
         "    mod.widgets.ReadoutBoxBase = #(ReadoutBox::register_widget(vm))\n    mod.widgets.ExternalProbeNote = Label{width: Fill}\n"),
        ("app/src/layout.rs", DENSITY, DENSITY + "                                probe_ext := mod.widgets.ExternalProbeNote{visible: false}\n"),
    ],
    "G5G6": [("app/src/layout.rs", DENSITY, DENSITY
              + "                                dx_bold := Labelbold{visible: false width: Fill}\n"
              + "                                dx_fixed := PropertyNote{visible: false width: 120}\n")],
}

name = sys.argv[1]
files = []
for rel, old, new in EDITS[name]:
    p = os.path.join(TRIAL, rel)
    t = open(p).read()
    assert t.count(old) == 1, (name, rel, t.count(old))
    open(p, "w").write(t.replace(old, new))
    files.append(rel)
print("git checkout -- " + " ".join(sorted(set(files))))
