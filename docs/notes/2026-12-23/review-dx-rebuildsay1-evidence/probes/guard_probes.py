#!/usr/bin/env python3
"""Review DX: the guards' take-outs and steps to the side that need no build.

The guards read the sources at run time (std::fs::read_to_string of the trial's root), so an
edit to a source is seen by the built test binary without a build. Each probe: edit one file,
check the run count, run the guard's test alone, keep its result line and panic text, restore
the file with git checkout, check git status is empty.
"""
import os, re, subprocess, sys, time

TRIAL = "/Users/edwardtan/git/solid-new/.worktrees/new/reviewQm"
BIN = os.environ["DX_BIN"]
OUT = "/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dx/guard-probes.txt"
SETTLE = "mass_properties::settle::every_engine_approximation_reason_is_in_the_settle_table"

APPROX = "crates/engine/src/approximation.rs"
OPS = "vendor/csg_brep_model/src/ops.rs"
SHELL = "crates/engine/src/shell.rs"
IMPL_FROM = "impl From<Approximation> for BuildError {"
MOD_SEAMS = "#[cfg(test)]\nmod seams;"

PROBES = [
    ("T3a reworded fixed reason (Watchdog)", APPROX,
     "\"the exact build stopped at its elapsed time limit. Choose",
     "\"the exact build stopped at its elapsed time limit after a very long wait while checking the geometry. Choose"),
    ("T3b literal FinishDetail and WorkerStopped", APPROX, IMPL_FROM,
     "pub(crate) fn dx_probe_literals() -> [Approximation; 2] {\n    [Approximation::FinishDetail(\"probe literal finish detail\".into()), Approximation::WorkerStopped(\"probe literal worker stopped\".into())]\n}\n\n" + IMPL_FROM),
    ("T3c new facade sentence in blend_failure", OPS,
     "format!(\"the {size} mm {what} cannot be built along a selected edge\")",
     "format!(\"the {size} mm {what} hit a probe facade failure\")"),
    ("T3d reason built in a binding", APPROX, IMPL_FROM,
     "pub(crate) fn dx_probe_binding(n: usize) -> Approximation {\n    let why = format!(\"a binding wrapped later for {n} sides\");\n    Approximation::Explained(why.into())\n}\n\n" + IMPL_FROM),
    ("T3e format with short words", APPROX, IMPL_FROM,
     "pub(crate) fn dx_probe_short(n: usize) -> Approximation {\n    unsupported(format!(\"more than {n} faces\"))\n}\n\n" + IMPL_FROM),
    ("G1 a new variant of Approximation", APPROX,
     "    Explained(Arc<str>),\n}",
     "    Explained(Arc<str>),\n    DxProbe,\n}"),
    ("G2a a reason made in another file of the engine (shell.rs, literal)", SHELL, MOD_SEAMS,
     "pub(crate) fn dx_probe_other_file() -> crate::approximation::Approximation {\n    crate::approximation::Approximation::Explained(\"a probe reason made in the shell's own file\".into())\n}\n\n" + MOD_SEAMS),
    ("G2b a reason passed through a function parameter (shell.rs)", SHELL, MOD_SEAMS,
     "fn dx_reason(words: &str) -> crate::approximation::Approximation {\n    crate::approximation::Approximation::Explained(words.into())\n}\n\npub(crate) fn dx_probe_parameter() -> crate::approximation::Approximation {\n    dx_reason(\"words passed in through a parameter that no row of the table has\")\n}\n\n" + MOD_SEAMS),
    ("G3 a facade sentence in a function the scan does not name", OPS,
     "fn corner_failure(",
     "fn dx_probe_failure(size: f64) -> BrepError {\n    BrepError::Kernel(format!(\"the {size} mm fillet meets a probe sentence that no row of the table has\"))\n}\n\nfn corner_failure("),
    ("G4a one word after {size} changed to a short word found later in the row ('mm' -> 'in')", OPS,
     "format!(\"the {size} mm {what} cannot end at {at}, where the selected edge ends\")",
     "format!(\"the {size} in {what} cannot end at {at}, where the selected edge ends\")"),
    ("G4b one word after {at} changed ('selected' -> 'chosen')", OPS,
     "format!(\"the {size} mm {what} cannot end at {at}, where the selected edge ends\")",
     "format!(\"the {size} mm {what} cannot end at {at}, where the chosen edge ends\")"),
    ("G4c one word after {what} changed by a word found later ('cannot end at' -> 'can end at')", OPS,
     "format!(\"the {size} mm {what} cannot end at {at}, where the selected edge ends\")",
     "format!(\"the {size} mm {what} can end at {at}, where the selected edge ends\")"),
]


def runs_on_machine():
    out = subprocess.run(["ps", "-Ao", "command"], capture_output=True, text=True).stdout
    return len([l for l in out.splitlines() if re.search(r"target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]", l)])


def status():
    return subprocess.run(["git", "status", "--short"], cwd=TRIAL, capture_output=True, text=True).stdout.strip()


def main():
    log = open(OUT, "w")
    assert status() == "", "trial not clean"
    for name, rel, old, new in PROBES:
        path = os.path.join(TRIAL, rel)
        text = open(path).read()
        assert text.count(old) == 1, f"{name}: anchor found {text.count(old)} times"
        open(path, "w").write(text.replace(old, new))
        count = runs_on_machine()
        assert count < 2, f"{count} runs of the app's tests on the machine"
        start = subprocess.run(["date"], capture_output=True, text=True).stdout.strip()
        env = dict(os.environ, RUST_TEST_THREADS="4", CARGO_BUILD_JOBS="4")
        r = subprocess.run([BIN, SETTLE], cwd=os.path.join(TRIAL, "app"), capture_output=True, text=True, env=env)
        subprocess.run(["git", "checkout", "--", rel], cwd=TRIAL, check=True)
        assert status() == "", f"{name}: not restored"
        res = [l for l in r.stdout.splitlines() if l.startswith("test result")]
        panic = []
        grab = False
        for l in (r.stdout + r.stderr).splitlines():
            if "panicked at" in l:
                grab = True
            if grab:
                panic.append(l)
            if grab and (l.startswith("note:") or len(panic) > 12):
                break
        log.write(f"=== {name}\n  file {rel}; start {start}; app-test runs before: {count}; exit {r.returncode}\n  {res[0] if res else '(no result line)'}\n")
        for l in panic:
            log.write("  | " + l + "\n")
        log.write(f"  restored: git status --short empty: {status() == ''}\n\n")
        log.flush()
    log.close()


if __name__ == "__main__":
    main()
