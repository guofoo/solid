"""Take-outs on probe-trial2: each put back alone, run, restored (with a fresh mtime).
Usage: python3 -I takeouts2.py <name>   (h | pending)"""
import os, shutil, subprocess, sys, time
R = "/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ch"
P = f"{R}/probe-trial2"
f = f"{P}/app/src/combine.rs"
orig = f"{R}/orig2/combine.rs"
name = sys.argv[1]
s = open(orig).read()
if name == "h":
    a = s.index("    pub(super) fn failed_input(&self, id: ItemId) -> Option<&Item> {")
    b = s.index("    /// An input of this feature, at any depth, is still being built")
    old_fn = '''    pub(super) fn failed_input(&self, id: ItemId) -> Option<&Item> {
        if let Some(row) = self.history.row(id) { return self.doc.item(row.waiting_for?); }
        if self.failures.is_empty() { return None; }
        let mut input = self.evaluated_inputs(id).into_iter().find(|i| self.failures.contains_key(&i.id))?;
        while let Some(next) = self.evaluated_inputs(input.id).into_iter().find(|i| self.failures.contains_key(&i.id)) {
            input = next;
        }
        Some(input)
    }

'''
    s = s[:a] + old_fn + s[b:]
    filt = ["editor_entry::tests::law_v::finding", "editor_entry::tests::review_ch2::ch2_routes"]
elif name == "pending":
    old = "|k| self.failures.contains_key(&k),\n            )?;"
    assert s.count(old) == 1, s.count(old)
    s = s.replace(old, "|_| false,\n            )?;")
    filt = ["refresh::tests::orders::", "editor_entry::tests::review_ch2::ch2_pending_stale"]
open(f, "w").write(s)
env = dict(os.environ, CARGO_BUILD_JOBS="4", RUST_TEST_THREADS="4", REVIEW_CH_OUT=f"{R}/out2-takeout-{name}", REVIEW_CH_TAG=f"takeout-{name}", REVIEW_CH_SEEDS="5")
os.makedirs(env["REVIEW_CH_OUT"], exist_ok=True)
print("start", subprocess.run(["date"], capture_output=True, text=True).stdout.strip(), flush=True)
try:
    r = subprocess.run(["timeout", "2400", "cargo", "test", "--release", "--offline", "-p", "solid", "--", *filt],
                       cwd=P, env=env, capture_output=True, text=True)
    open(f"{R}/takeout2-{name}.log", "w").write(r.stdout + r.stderr)
    print("exit", r.returncode, flush=True)
finally:
    shutil.copyfile(orig, f)
    os.utime(f, None)
    same = subprocess.run(["/usr/bin/cmp", orig, f]).returncode == 0
    print("restored", same, "end", subprocess.run(["date"], capture_output=True, text=True).stdout.strip(), flush=True)
