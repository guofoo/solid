"""Round 3 Item 3: Run Round 3's 5 take-outs (R3P, R3S, R3C, R3H, R3W) + 2 of Round 2's (LA, LD2), each alone, red, restored, green."""
import json
import os
import subprocess
import time

TREE = "/Users/edwardtan/git/solid-new/.worktrees/new/trialC"
ROOT = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dc"
LOG = os.path.join(ROOT, "runs_r3.log")

TAKEOUTS = [
    (
        "R3P",
        "app/src/commands.rs",
        "        if let Some((key, typed)) = kept { self.keep_refused_field(cx, key, &typed); }",
        "        let _ = kept; // take-out R3P",
        "tests::focus_held::refusals::a_refusal_in_the_panel_keeps_the_keys",
    ),
    (
        "R3S",
        "app/src/inspect_view.rs",
        "            if let Some(typed) = kept { self.keep_refused_field(cx, path[0], &typed); }",
        "            let _ = kept; // take-out R3S",
        "tests::focus_held::refusals::a_refusal_in_a_form_keeps_the_keys",
    ),
    (
        "R3C",
        "app/src/tree_menu.rs",
        "            return !matches!(event, Event::MouseDown(m) if self.text_field_at(cx, m.abs).is_some());",
        "            return true; // take-out R3C",
        "tests::focus_held::lists::an_open_list_keeps_the_keys_from_the_part_and_closes_with_its_turn",
    ),
    (
        "R3H",
        "app/src/panel_text.rs",
        "                // Law D: a form whose fields the texts hold at times (an existing Sketch Row's)\n                // gives the keys back to the field it refuses, as a form of `UNHELD` does.\n                text.held.set(Some(key));",
        "                // take-out R3H",
        "tests::focus_held::refusals::a_refusal_in_a_sketch_keeps_the_keys",
    ),
    (
        "R3W",
        "app/src/dimension_edit.rs",
        "                        if let (Some(key), Some((_, _, text))) = (pending.kept, &pending.submitted) {\n                            self.keep_refused_field(cx, key, text);\n                        }",
        "                        let _ = pending.kept; // take-out R3W",
        "tests::focus_held::refusals::a_refusal_in_a_sketch_keeps_the_keys",
    ),
    (
        "LA",
        "app/src/main.rs",
        "if self.tree_menu_open(cx) && !cx.key_focus_takes_text() {",
        "if false && self.tree_menu_open(cx) && !cx.key_focus_takes_text() {",
        "tests::focus_held::lists::an_open_list_keeps_the_keys_from_the_part_and_closes_with_its_turn",
    ),
    (
        "LD2",
        "app/src/panel_text.rs",
        "        if answer == Answer::Refused && keep.is_none() && keys.len() == 1 { keep = Some(keys[0]); }",
        "        if false && answer == Answer::Refused && keep.is_none() && keys.len() == 1 { keep = Some(keys[0]); }",
        "tests::focus_held::a_refused_name_keeps_the_keys",
    ),
]


def now_str():
    return subprocess.run(["date", "+%Y-%m-%d %H:%M:%S %Z"], capture_output=True, text=True).stdout.strip()


def wait_ps_ok():
    while True:
        out = subprocess.run(
            "ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'",
            shell=True, capture_output=True, text=True,
        ).stdout.strip()
        n = int(out) if out.isdigit() else 99
        if n <= 1:
            return n
        print(f"refused: ps={n} at {now_str()}; waiting 10s...", flush=True)
        time.sleep(10)


def restore():
    subprocess.run(["git", "checkout", "HEAD", "--", "app/src"], cwd=TREE, check=True)
    st = subprocess.run(["git", "status", "--short"], cwd=TREE, capture_output=True, text=True, check=True).stdout.strip()
    assert st == "", f"tree not clean after restore: {st!r}"


def run_test(label, filt):
    ps = wait_ps_ok()
    start = now_str()
    env = os.environ.copy()
    env["CARGO_BUILD_JOBS"] = "4"
    env["RUST_TEST_THREADS"] = "4"
    cmd = ["cargo", "test", "--release", "--offline", "-p", "solid", "--bin", "solid", "--", filt]
    with open(LOG, "a") as f:
        f.write(f"=== RUN: {label} | start={start} | ps={ps} ===\nCMD: CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 {' '.join(cmd)}\n")
    proc = subprocess.run(cmd, cwd=TREE, env=env, capture_output=True, text=True)
    end = now_str()
    with open(LOG, "a") as f:
        f.write(f"=== END: {label} | end={end} | exit={proc.returncode} ===\n")
    log_path = os.path.join(ROOT, f"r3_takeout_{label}.log")
    with open(log_path, "w") as f:
        f.write(proc.stdout)
        if proc.stderr:
            f.write("\n--- STDERR ---\n")
            f.write(proc.stderr)
    return ps, start, end, proc.returncode, proc.stdout + "\n" + proc.stderr, log_path


def extract_panic(output):
    lines = output.splitlines()
    for i, line in enumerate(lines):
        if "panicked at " in line:
            snippet = [line]
            for j in range(i + 1, min(i + 5, len(lines))):
                if lines[j].strip():
                    snippet.append(lines[j])
            return " | ".join(snippet)
    return "(no panic line found)"


def main():
    restore()
    results = []
    try:
        for name, rel, target, repl, filt in TAKEOUTS:
            path = os.path.join(TREE, rel)
            with open(path) as f:
                src = f.read()
            assert src.count(target) == 1, f"{name}: target count {src.count(target)} in {rel}"
            with open(path, "w") as f:
                f.write(src.replace(target, repl, 1))
            print(f"Running take-out {name} ({filt})...", flush=True)
            ps, start, end, rc, out, log_path = run_test(f"r3_{name}", filt)
            restore()
            panic = extract_panic(out)
            res_line = [l for l in out.splitlines() if l.startswith("test result:")]
            entry = {
                "name": name, "file": rel, "filter": filt, "ps": ps,
                "start": start, "end": end, "exit": rc,
                "result": res_line[-1] if res_line else "", "panic": panic, "log": log_path,
            }
            results.append(entry)
            print(f"  {name}: exit={rc} | {entry['result']} | {panic[:180]}", flush=True)
    finally:
        restore()

    # Restored green verification of every affected test
    restored = {}
    for lbl, filt in [
        ("r3_restored_refusals", "tests::focus_held::refusals::"),
        ("r3_restored_lists", "tests::focus_held::lists::"),
        ("r3_restored_refused_name", "tests::focus_held::a_refused_name_keeps_the_keys"),
    ]:
        ps, start, end, rc, out, log_path = run_test(lbl, filt)
        res_line = [l for l in out.splitlines() if l.startswith("test result:")]
        restored[lbl] = {"ps": ps, "start": start, "end": end, "exit": rc, "result": res_line[-1] if res_line else ""}
        print(f"  {lbl}: exit={rc} | {restored[lbl]['result']}", flush=True)

    with open(os.path.join(ROOT, "r3_takeouts.json"), "w") as f:
        json.dump({"takeouts": results, "restored": restored}, f, indent=2)
    print("DONE r3 takeouts")


if __name__ == "__main__":
    main()
