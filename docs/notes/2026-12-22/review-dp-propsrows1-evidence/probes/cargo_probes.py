"""Take-outs that need a rebuild: edit, cargo test one filter (4 threads, release, offline,
foreground), restore with git checkout. Usage: cargo_probes.py NAME..."""
import os, subprocess, sys, time
sys.path.insert(0, os.path.dirname(__file__))
from guard_probes import apply, WT, after, rep

SETTLE = "mass_properties::settle::settle_keeps_fitting_panels_still_and_only_grows_non_fitting_ones"
WRAP = "mass_properties::wrap::every_full_width_label_in_properties_is_in_the_table"
LY = "app/src/layout.rs"
ANCH = "                                edges_said := PropertyNote{visible: false}"
TPL = "    let PropertyNote = Label{width: Fill height: Fit text: \"\" draw_text.color: #x6b7280}"

PROBES = {
    "3": (SETTLE, [rep("app/src/refresh.rs", "            inner.set_item(self.s.props_item);\n", "")]),
    "4": (WRAP, [after(TPL, None, None)] if False else [
        after(LY, TPL, '    let WideNote = Label{width: Fill height: Fit text: "" draw_text.color: #x6b7280}'),
        after(LY, ANCH, '                                probe_template := WideNote{visible: false}')]),
    "5a-two-deep": (WRAP, [
        after(LY, TPL, '    let ProbeA = Label{width: Fill height: Fit text: "" draw_text.color: #x6b7280}\n    let ProbeB = ProbeA{}'),
        after(LY, ANCH, '                                probe_b := ProbeB{visible: false}')]),
    "5b-fit-over-fill": (WRAP, [
        after(LY, ANCH, '                                probe_fit := PropertyNote{visible: false width: Fit}')]),
    "5c-not-a-label": (WRAP, [
        after(LY, ANCH, '                                probe_md := Markdown{visible: false width: Fill body: "a full-width text that is not a Label and wraps over several rows in the panel"}')]),
    "5d-two-deep-fill-in-middle": (WRAP, [
        after(LY, TPL, '    let ProbeC = Label{height: Fit text: ""}\n    let ProbeD = ProbeC{width: Fill}\n    let ProbeE = ProbeD{draw_text.color: #x6b7280}'),
        after(LY, ANCH, '                                probe_e := ProbeE{visible: false}')]),
}


def run(name):
    test, edits = PROBES[name]
    files = sorted({e[1] for e in edits})
    assert subprocess.run(["git", "-C", WT, "status", "--short"], capture_output=True, text=True).stdout.strip() == ""
    cnt = subprocess.run("ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'",
                         shell=True, capture_output=True, text=True).stdout.strip()
    try:
        for e in edits:
            apply(e)
        diff = subprocess.run(["git", "-C", WT, "diff", "--unified=0"], capture_output=True, text=True).stdout
        env = dict(os.environ, CARGO_BUILD_JOBS="4", RUST_TEST_THREADS="4")
        t0 = time.time()
        start = time.strftime("%H:%M:%S")
        r = subprocess.run(["cargo", "test", "--release", "--offline", "-p", "solid", "--bin", "solid", "--", test],
                           cwd=WT, capture_output=True, text=True, env=env, timeout=1800)
        out = r.stdout + r.stderr
        print(f"=== {name} (count before {cnt}; started {start}; exit {r.returncode}; {time.time()-t0:.0f} s)")
        for l in diff.splitlines():
            if l.startswith(("+", "-")) and not l.startswith(("+++", "---")):
                print("   ", l[:200])
        keep = [l for l in out.splitlines() if "panicked at" in l or "rows failed" in l or "test result" in l
                or l.startswith("[win") or "left:" in l or "right:" in l or "assertion" in l or l.startswith("error")]
        for l in keep[:14]:
            print("   >", l[:600])
    finally:
        subprocess.run(["git", "-C", WT, "checkout", "--", *files], check=True)
    assert subprocess.run(["git", "-C", WT, "status", "--short"], capture_output=True, text=True).stdout.strip() == ""


for n in sys.argv[1:]:
    run(n)
