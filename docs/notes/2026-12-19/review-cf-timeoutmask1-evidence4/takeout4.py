import sys
p = sys.argv[1]; name = sys.argv[2]
s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, (name, s.count(old))
    s = s.replace(old, new)
if name == "T1":
    rep("Err(e) if e.gave_up_for_time()\n                || (matches!(e.kind, crate::BuildErrorKind::Cancelled) && deadline.expired() && !stop())",
        "Err(e) if e.gave_up_for_time()")
elif name == "T2a":
    # second attempt on the same engine, fresh budget, when the first Ready came late
    rep("            Refinement::Ready(mesh) => { trace(&mesh, started); Ok(mesh) }\n            Refinement::Unsupported(Some(reason)) => {\n                let mut mesh = preview.map_err",
        "            Refinement::Ready(mesh) => {\n                if deadline.expired() {\n                    let again = BuildBudget::new(deadline.clock.allowance()); { use std::io::Write; let mut f = std::fs::OpenOptions::new().create(true).append(true).open(\"/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-timeoutmask1/t2a_marks.txt\").unwrap(); let _ = writeln!(f, \"second attempt\"); }\n                    if let Refinement::Ready(m2) = self.exact_until(solid, stop, &again, false)? { trace(&m2, started); return Ok(m2); }\n                }\n                trace(&mesh, started); Ok(mesh) }\n            Refinement::Unsupported(Some(reason)) => {\n                let mut mesh = preview.map_err")
elif name == "T2b":
    # second attempt inside exact_until on a fresh worker when the answer was late and Ready
    rep("        if timed_out {\n            self.retired_wait = Some(exact.retire());",
        "        if expired && !timed_out && matches!(result, Ok(Refinement::Ready(_))) {\n            let mut fresh = crate::exact::Exact::default();\n            let _ = fresh.build(solid, self.batch, &|| false, extrusion_next_faces);\n        }\n        if timed_out {\n            self.retired_wait = Some(exact.retire());")
elif name == "T3":
    rep("let worker_timed_out = self.exact.as_ref().is_some_and(crate::exact::Exact::timed_out);",
        "let worker_timed_out = false;")
elif name == "V1":
    rep('const NAME: &str = "mesh_engine::tests::late_truth_runs_a_single_exact_pass_by_kernel_counts";',
        'const NAME: &str = "mesh_engine::tests::late_truth_runs_a_single_exact_pass_by_kernel_count";')
else:
    raise SystemExit("unknown")
open(p, "w").write(s)
print("applied", name)
