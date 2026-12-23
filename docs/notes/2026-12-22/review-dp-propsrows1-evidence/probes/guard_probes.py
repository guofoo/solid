"""Item 4 (and 5): put a fault in the sources, run one guard from the already-built test binary
(the guards read the sources as text at run time), restore with git checkout.
Usage: guard_probes.py NAME... (or all)"""
import os, subprocess, sys, time

WT = "/Users/edwardtan/git/solid-new/.worktrees/new/reviewP"
BIN = WT + "/target/release/build/solid/10fe08cddc95ded0/out/solid-10fe08cddc95ded0"
R = "/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dp"
GUARD = "mass_properties::settle::every_engine_approximation_reason_is_in_the_settle_table"
WRAP = "mass_properties::wrap::every_full_width_label_in_properties_is_in_the_table"

def rep(path, old, new, count=1):
    return ("rep", path, old, new, count)

def after(path, anchor, text):
    return ("after", path, anchor, text)

ME = "crates/engine/src/mesh_engine.rs"
OPS = "vendor/csg_brep_model/src/ops.rs"
DW = "crates/engine/src/display_worker.rs"
WK = "crates/worker/src/lib.rs"
AP = "crates/engine/src/approximation.rs"
LY = "app/src/layout.rs"
CAB = 'pub(crate) const CHAMFER_AS_BEFORE: &str'

PROBES = {
    # The report's take-outs.
    "2a": (GUARD, [after(OPS, '(None, Some((r, at))) if r <= t + 1e-6 => detail(format!("a wall of {} is thicker than the {} round at {} allows: its inside would turn inside out there", mm(t), mm(r), point(at))),',
                         '            (None, Some((r, _))) if r > 1e9 => detail(format!("a wall of {} cannot follow a synthetic probe ridge", mm(t))),')]),
    "2b": (GUARD, [rep(ME, '"the Chamfer is cut at its size in triangles on the exact body before it"',
                       '"the Chamfer is cut at its exact size in triangles on the exact body before it"')]),
    "2c": (GUARD, [after(ME, CAB, 'fn probe_after_early_cfg_test() -> Approximation { Approximation::Explained("a literal reason placed after an early cfg test marker".into()) }')]),
    "2d-i": (GUARD, [after(DW, '|exit| preview.on_exit("display preview", exit),', '            |exit| preview.on_exit("display probe", exit),')]),
    "2d-ii": (GUARD, [rep(WK, "    Stopped,\n    Panicked,\n}", "    Stopped,\n    Panicked,\n    Killed,\n}"),
                      rep(WK, '            Self::Panicked => "worker panicked",', '            Self::Panicked => "worker panicked",\n            Self::Killed => "worker killed",')]),
    # One step to the side.
    "s1-in-test-mod": (GUARD, [after(ME, "mod tests {", '    fn probe_in_test_module() -> Approximation { Approximation::Explained("a literal reason inside the test module only".into()) }')]),
    "s2-after-test-mod": (GUARD, [("append", ME, '\nfn probe_after_test_module() -> Approximation { Approximation::Explained("a literal reason on the line after the test module".into()) }\n')]),
    "s3-cfg-fn-nested": (GUARD, [after(ME, CAB, '#[cfg(test)]\nfn probe_nested() -> u32 { let x = { if true { { 1 } } else { 2 } }; match x { 1 => { 3 } _ => { 4 } } }\nfn probe_after_nested() -> Approximation { Approximation::Explained("a reason after a test function with nested braces".into()) }')]),
    "s4-cfg-use": (GUARD, [after(ME, CAB, '#[cfg(test)]\nuse std::collections::BTreeMap as ProbeMap;\nfn probe_after_use() -> Approximation { Approximation::Explained("a reason after a test-only use line".into()) }')]),
    "s5-cfg-in-string": (GUARD, [after(ME, CAB, 'const PROBE_TEXT: &str = "#[cfg(test)] in a string";\nfn probe_after_string() -> Approximation { Approximation::Explained("a reason after a string holding the attribute".into()) }')]),
    "s5b-cfg-in-raw-string": (GUARD, [after(ME, CAB, 'const PROBE_RAW: &str = r#"#[cfg(test)] fn x() {"#;\nfn probe_after_raw() -> Approximation { Approximation::Explained("a reason after a raw string holding the attribute".into()) }')]),
    "s5c-cfg-in-char-and-lifetime": (GUARD, [after(ME, CAB, "fn probe_life<'a>(s: &'a str) -> &'a str { let _c = '{'; s }\n#[cfg(test)]\nfn probe_t() {}\nfn probe_after_life() -> Approximation { Approximation::Explained(\"a reason after a lifetime and a brace char\".into()) }")]),
    "s6-third-link": (GUARD, [rep(ME, '''    let built = if as_before {
        "the Chamfer is built as before: set back by less than its size where its faces meet at more than a right angle, and by more where they meet at less"
    } else {''', '''    let built = if as_before {
        "the Chamfer is built as before: set back by less than its size where its faces meet at more than a right angle, and by more where they meet at less"
    } else if cause == &Approximation::Volume {
        "the Chamfer is cut as a third link on a body made again from its sketch in triangles"
    } else {''')]),
    "s7-new-variant": (GUARD, [rep(AP, "    Explained(Arc<str>),\n}", "    Explained(Arc<str>),\n    Overrun,\n}"),
                               rep(AP, '            Self::WorkerStart => "the exact worker could not start",', '            Self::WorkerStart => "the exact worker could not start",\n            Self::Overrun => "the exact build ran past the end of its plan, which is a sentence long enough to wrap onto more rows than the table has for any short reason",')]),
    "s7b-reworded-fixed-reason": (GUARD, [rep(AP, '            Self::Watchdog => "the exact build stopped at its elapsed time limit. Choose Rebuild in the row\'s menu (right button) to try again",',
                                              '            Self::Watchdog => "the exact build stopped at its elapsed time limit, which a busy machine can reach on any part with many features. Choose Rebuild in the row\'s menu (right button) to try again, or Suppress the last feature first",')]),
    "s8-format-elsewhere": (GUARD, [("append", "crates/engine/src/shell.rs", '\nfn probe_fmt(n: usize) -> crate::approximation::Approximation { crate::approximation::Approximation::Explained(format!("a shell of {n} walls on a lofted face is built from triangles").into()) }\n')]),
    "s9-short-new-words": (GUARD, [after(ME, CAB, 'fn probe_short(n: usize) -> crate::BuildError { crate::approximation::unsupported(format!("more than {n} faces")) }')]),
    "s9b-reworded-literal-short-words": (GUARD, [after(ME, CAB, 'fn probe_short2() -> crate::BuildError { crate::approximation::unsupported("an outline crosses itself twice") }')]),
    "s8b-format-via-binding": (GUARD, [after(ME, CAB, 'fn probe_bound(n: usize) -> Approximation { let why: std::sync::Arc<str> = format!("{n} copies of a feature on a curved face are built from triangles").into(); Approximation::Explained(why) }')]),
    "s8c-finishdetail-literal": (GUARD, [after(ME, CAB, 'fn probe_fd() -> Approximation { Approximation::FinishDetail("a finish on a seam edge of a revolved face is built from triangles".into()) }')]),
    "s8d-workerstopped-literal": (GUARD, [after(ME, CAB, 'fn probe_ws() -> Approximation { Approximation::WorkerStopped("The exact refinement worker was stopped by the system".into()) }')]),
    # Item 5: the wrap guard.
}

def apply(edit):
    kind, path = edit[0], os.path.join(WT, edit[1])
    s = open(path).read()
    if kind == "rep":
        old, new = edit[2], edit[3]
        assert s.count(old) == 1, f"{edit[1]}: anchor count {s.count(old)}: {old[:60]!r}"
        s = s.replace(old, new)
    elif kind == "after":
        anchor, text = edit[2], edit[3]
        assert s.count(anchor) >= 1, f"{edit[1]}: anchor missing {anchor[:60]!r}"
        i = s.index(anchor)
        j = s.index("\n", i) + 1
        s = s[:j] + text + "\n" + s[j:]
    elif kind == "append":
        s = s + edit[2]
    open(path, "w").write(s)

def line_of(path, needle):
    for n, ln in enumerate(open(os.path.join(WT, path)), 1):
        if needle in ln:
            return n
    return None

def run(name, test, edits):
    files = sorted({e[1] for e in edits})
    st = subprocess.run(["git", "-C", WT, "status", "--short"], capture_output=True, text=True).stdout
    assert st.strip() == "", f"tree not clean before {name}: {st}"
    try:
        for e in edits:
            apply(e)
        diff = subprocess.run(["git", "-C", WT, "diff", "--unified=0"], capture_output=True, text=True).stdout
        env = dict(os.environ, RUST_TEST_THREADS="4")
        t0 = time.strftime("%H:%M:%S")
        r = subprocess.run([WT + "/tools/gate/cargo-runner.sh", BIN, test, "--exact"], cwd=WT + "/app",
                           capture_output=True, text=True, env=env, timeout=600)
        out = r.stdout + r.stderr
        lines = [l for l in out.splitlines() if "panicked at" in l or l.startswith("engine approx") or "SETTLE_OUTCOMES" in l
                 or l.startswith("crates/") or l.startswith("Approximation::") or l.startswith("vendor/") or "test result" in l or "left:" in l or "right:" in l or "assertion" in l]
        added = [l for l in diff.splitlines() if l.startswith("+") and not l.startswith("+++")]
        where = [l for l in diff.splitlines() if l.startswith("@@")]
        print(f"=== {name} ({t0}, exit {r.returncode}) hunks: {where}")
        for a in added:
            print("   +", a[1:][:200])
        for l in lines:
            print("   >", l[:700])
    finally:
        subprocess.run(["git", "-C", WT, "checkout", "--", *files], check=True)
    st = subprocess.run(["git", "-C", WT, "status", "--short"], capture_output=True, text=True).stdout
    assert st.strip() == "", f"tree not clean after {name}: {st}"

if __name__ == "__main__":
    names = sys.argv[1:]
    cnt = subprocess.run("ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'",
                         shell=True, capture_output=True, text=True).stdout.strip()
    print("app test runs on the machine before:", cnt)
    for n in names:
        test, edits = PROBES[n]
        run(n, test, edits)
