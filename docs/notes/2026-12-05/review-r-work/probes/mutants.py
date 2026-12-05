"""Review R, part 2: put back each of the six faults, one at a time, in the scratch copy, and keep each test binary."""
import json, os, shutil, subprocess, sys
from pathlib import Path
ROOT=Path('/Users/edwardtan/git/solid-new/.worktrees/tester'); R=Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewR')
SRC=R/'mutant/src'; BIN=R/'mutant/bin'; BIN.mkdir(exist_ok=True)
B='crates/engine/src/bindings.rs'; H='crates/engine/src/hole_copies.rs'; C='app/src/combine.rs'
M={
 'M1-sketch-copy-from-surface-under-it': (B,
  "        let face = match entry {\n            Begins::OnFace(face) => Some(face),",
  "        // MUTANT M1: a moved copy is drilled from the surface over it (the along-axis path).\n"
  "        if origin == DrillOrigin::Moved && matches!(entry, Begins::InMaterial) {\n"
  "            if let Some((_, top, _)) = hits.iter().filter(|(_, f, _)| dot(f.normal, n) > 0.).max_by(|a, b| a.0.total_cmp(&b.0)) { entry = Begins::OnFace(*top); }\n"
  "        }\n"
  "        let face = match entry {\n            Begins::OnFace(face) => Some(face),", 'model'),
 'M2-seat-test-skipped-on-face': (B,
  ".filter(|_| origin == DrillOrigin::Moved || face.is_none())",
  ".filter(|_| face.is_none()) /* MUTANT M2 */", 'model'),
 'M3-plane-tolerance-by-largest-coordinate': (H,
  "    let scale: f64 = (0..3).map(|i| n[i].abs() * (a[i].abs() + b[i].abs())).sum();\n    128. * f64::EPSILON * scale.max(1.)",
  "    let _ = n; // MUTANT M3\n    1e-9 * a.iter().chain(&b).fold(1., |m: f64, v| m.max(v.abs()))", 'model'),
 'M4-fixed-same-cut-shortcut': (B,
  "        for d in &near {\n            let bound = holes::additional_volume_bound(",
  "        for d in &near { // MUTANT M4: the old SAME_CUT of 1e-6 mm stands in for measuring\n"
  "            let gap = sub(this.from, d.extent.from);\n"
  "            if dot(d.extent.drill, this.drill) >= 1. - 1e-12 && dot(gap, gap).sqrt() <= 1e-6\n"
  "                && this.length.unwrap_or(f64::INFINITY) <= d.extent.length.unwrap_or(f64::INFINITY) + 1e-6 {\n"
  "                return Ok(Some((Some(d.index), holes::CutProof::Contained)));\n"
  "            }\n"
  "        }\n"
  "        for d in &near {\n            let bound = holes::additional_volume_bound(", 'model'),
 'M5-count-of-owned-drill-entries': (B,
  "    let report = crate::HoleCount { owner, cut: cuts.len() as u32, of: count as u32 };",
  "    // MUTANT M5: a repeater counts the drill entries it owns, not the seed's own\n"
  "    let report = if repeated { crate::HoleCount { owner, cut: cuts.iter().filter(|(i, _)| slot(*i) != 0).count() as u32, of: (0..count).filter(|&i| slot(i) != 0).count() as u32 } }\n"
  "        else { crate::HoleCount { owner, cut: cuts.len() as u32, of: count as u32 } };", 'model'),
 'M6-untagged-nested-recipe': (C,
  "        } else {\n            let need_names = self.doc.is_hole_repeater(item.id)\n                || self.doc.parent_of(item.id).and_then(|id| self.doc.item(id))\n                    .is_some_and(|parent| matches!(parent.kind, Kind::Hole { .. }));\n            self.doc.history_recipe(item.id, need_names, omitted)\n        }",
  "        } else { // MUTANT M6: main's nested recipe, untagged unless the parent is a Hole\n            let need_names = self.doc.parent_of(item.id).and_then(|id| self.doc.item(id))\n                .is_some_and(|parent| matches!(parent.kind, Kind::Hole { .. }));\n            if need_names { self.doc.tagged_solid_of(item.id) } else { self.doc.solid_of(item.id) }\n        }", 'app'),
}
env=dict(os.environ,CARGO_BUILD_JOBS='6')
for name in (sys.argv[1:] or M):
    f,old,new,which=M[name]
    shutil.copyfile(ROOT/f,SRC/f); code=(SRC/f).read_text(); assert code.count(old)==1,(name,code.count(old))
    (SRC/f).write_text(code.replace(old,new))
    args=['cargo','test','--release','--offline','--no-run','--message-format=json']+(['-p','solid-model','--test','hole_copies'] if which=='model' else ['-p','solid','--bin','solid'])
    r=subprocess.run(args,cwd=SRC,env=env,capture_output=True,text=True)
    exe=[json.loads(l).get('executable') for l in r.stdout.splitlines() if l.startswith('{') and json.loads(l).get('executable')]
    print(name,'build exit',r.returncode,exe,flush=True)
    if r.returncode: print(r.stderr[-3000:])
    elif exe: shutil.copyfile(exe[-1],BIN/name); os.chmod(BIN/name,0o755)
    shutil.copyfile(ROOT/f,SRC/f)
print('restored', subprocess.run(['diff','-r','-q',str(ROOT/'crates'),str(SRC/'crates')],capture_output=True,text=True).stdout[:500], subprocess.run(['diff','-q',str(ROOT/C),str(SRC/C)],capture_output=True,text=True).stdout)
