"""Review CH take-outs: each repair put back alone in the private trial copy, the tests run,
the file restored from orig/ and checked byte for byte. Usage: python3 -I takeouts.py <name>...
Runs cargo with CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4, release, offline."""
import filecmp, os, shutil, subprocess, sys, time
from pathlib import Path

R = Path("/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ch")
T = R / "trial"
PROJ = "crates/model/src/document/projection.rs"
HIST = "crates/model/src/document/history.rs"
REPL = "app/src/replies.rs"
COMB = "app/src/combine.rs"

TAKEOUTS = {
    # The projection reads main's own inline walk (identical to the helper): expected green.
    "T1a_projection_inline_main": (PROJ, "            let body = self.projection_stock(id, owner, rolled)?;\n",
        """            let mut body = self.item(owner).filter(|body| body.is_body() && !rolled.contains(&owner))?;
            while let Some(parent) = self.parent_of(body.id).and_then(|id| self.item(id))
                .filter(|parent| parent.stock_input() == Some(body.id) && !rolled.contains(&parent.id)
                    && self.check_reference(id, parent.id, "").is_ok())
            {
                body = parent;
            }
""", "model"),
    # The projection stops using the helper and reads the stored author (no walk up).
    "T1b_projection_author": (PROJ, "            let body = self.projection_stock(id, owner, rolled)?;\n",
        "            let body = self.item(owner).filter(|body| body.is_body() && !rolled.contains(&owner))?;\n", "model"),
    # The history's walk by the stored author (main).
    "T2_history_walk": (HIST, """                    pending.extend(
                        self.history_support_ids(item)
                            .into_iter()
                            .filter_map(|id| self.item(id))
                            .map(|i| (i, false)),
                    );
""", "                    pending.extend(item.reference_ids().filter_map(|id| self.item(id)).map(|i| (i, false)));\n", "model"),
    # failed_support by the stored author (main).
    "T3_failed_support": (HIST, "        let mut supports: Vec<ItemId> = self.history_support_ids(item);\n",
        "        let mut supports: Vec<ItemId> = item.reference_ids().collect();\n", "model"),
    # (f): main's condition.
    "T4_replies_f": (REPL, """                    if (result.is_err() || result.as_ref().is_ok_and(|m| m.sketch_error.is_some()))
                        && self.s.history_covers(id)
                        || self.s.history.row(id).is_some()
                    {
                        continue;
                    }
""", "                    if result.is_err() && self.s.history_covers(id) || self.s.history.row(id).is_some() { continue; }\n", "app"),
    # evaluated_inputs by the stored author (main).
    "T5_combine_support_ids": (COMB, "self.doc.evaluated_support_ids(id).into_iter()", "self.doc.support_ids(id).into_iter()", "app"),
    # (g): restored_support without the free projected-edge clause (main).
    "T6_restored_support_g": (REPL, """                        || self.s.doc.sketch_attachment(i.id).is_some_and(|a| answer.history.rows.contains_key(&a.target))
                        || (self.s.doc.parent_of(i.id).is_none()
                            && self.s.doc.has_projected_part_references(i.id)
                            && self.s.doc.evaluated_support_ids(i.id).iter().any(|s| answer.history.rows.contains_key(s))));
""", """                        || self.s.doc.sketch_attachment(i.id).is_some_and(|a| answer.history.rows.contains_key(&a.target)));
""", "app"),
}

ENV = dict(os.environ, CARGO_BUILD_JOBS="4", RUST_TEST_THREADS="4")

def run(cmd, log):
    start = time.strftime("%H:%M:%S")
    with open(log, "w") as f:
        p = subprocess.run(cmd, cwd=T, env=ENV, stdout=f, stderr=subprocess.STDOUT)
    end = time.strftime("%H:%M:%S")
    return p.returncode, start, end

def summary(log):
    out = []
    lines = open(log, errors="replace").read().splitlines()
    for i, line in enumerate(lines):
        if line.startswith("test result") or line.startswith("test ") and ("FAILED" in line) or "error[" in line:
            out.append(line.rstrip())
        if "panicked at" in line:
            out.append(line.rstrip() + " | " + (lines[i + 1][:400] if i + 1 < len(lines) else ""))
    return out

for name in sys.argv[1:]:
    path, old, new, kind = TAKEOUTS[name]
    f = T / path
    text = f.read_text()
    assert text.count(old) == 1, f"{name}: the text to take out is not there once"
    f.write_text(text.replace(old, new))
    try:
        logs = []
        if kind == "model":
            log = R / f"takeout-{name}-model.log"
            logs.append((log, run(["cargo", "test", "--release", "--offline", "-p", "solid-model", "--test", "projection_history"], log)))
        log = R / f"takeout-{name}-app.log"
        logs.append((log, run(["cargo", "test", "--release", "--offline", "-p", "solid", "--",
            "editor_entry::tests::law_v::", "editor_entry::tests::jobs::walkup_entry_follows_recovered_stock"], log)))
    finally:
        shutil.copy2(R / "orig" / path, f)
        assert filecmp.cmp(R / "orig" / path, f, shallow=False), f"{name}: not restored"
        # A restored file keeps orig's old time, which cargo would take as unchanged: touch it.
        os.utime(f, None)
    for log, (code, start, end) in logs:
        print(f"== {name} {log.name} exit={code} {start}-{end}", flush=True)
        for l in summary(log):
            print(f"   {l}", flush=True)
    print(f"== {name} restored", flush=True)
