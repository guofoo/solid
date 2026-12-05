"""Review R replay, step 4: put back each fault alone in the private copy (mutant/src, refreshed to 606b71a8); keep each test binary."""
import json, os, shutil, subprocess, sys
from pathlib import Path
ROOT=Path('/Users/edwardtan/git/solid-new/.worktrees/tester'); R=Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewR')
SRC=R/'mutant/src'; BIN=R/'mutant/bin2'; BIN.mkdir(exist_ok=True)
B='crates/engine/src/bindings.rs'; H='crates/engine/src/hole_copies.rs'; C='app/src/combine.rs'; D='crates/model/src/document.rs'
M={
 'P1-plane-only-seat': [(B,"        let curved_seat = self.recess.is_some() && round_seed.is_some();",
   "        let round_seed: Option<FacePick> = None; // MUTANT P1: the plane-only seat test\n        let curved_seat = self.recess.is_some() && round_seed.is_some();")],
 'P2-close-limit-removed': [(B,"if distance > roundoff && distance + rim_displacement < holes::BORE_SEPARATION_MM {",
   "if distance > roundoff && distance + rim_displacement < 0. * holes::BORE_SEPARATION_MM { // MUTANT P2")],
 'M1-moved-copy-from-surface': [(B,"        let face = match entry {\n            Begins::OnFace(face) => Some(face),",
  "        // MUTANT M1: a moved copy is drilled from the surface over it.\n"
  "        if origin == DrillOrigin::Moved && matches!(entry, Begins::InMaterial) {\n"
  "            if let Some((_, top, _)) = hits.iter().filter(|(_, f, _)| dot(f.normal, n) > 0.).max_by(|a, b| a.0.total_cmp(&b.0)) { entry = Begins::OnFace(*top); }\n"
  "        }\n"
  "        let face = match entry {\n            Begins::OnFace(face) => Some(face),")],
 'M3-plane-tolerance-by-largest-coordinate': [(H,"    let scale: f64 = (0..3).map(|i| n[i].abs() * (a[i].abs() + b[i].abs())).sum();\n    128. * f64::EPSILON * scale.max(1.)",
  "    let _ = n; // MUTANT M3\n    1e-9 * a.iter().chain(&b).fold(1., |m: f64, v| m.max(v.abs()))")],
 'M5-count-of-owned-drill-entries': [(B,"    let report = crate::HoleCount {\n        owner,\n        cut: cuts.len() as u32,\n        of: count as u32,\n    };",
  "    // MUTANT M5: a repeater counts the drill entries it owns\n    let report = if repeated { crate::HoleCount { owner, cut: cuts.iter().filter(|(i, _)| slot(*i) != 0).count() as u32, of: (0..count).filter(|&i| slot(i) != 0).count() as u32 } }\n        else { crate::HoleCount { owner, cut: cuts.len() as u32, of: count as u32 } };")],
 'M6-untagged-nested-recipe': [(D,"            let need_names = self.is_hole_repeater(item.id)\n                || self.parent_of(item.id).and_then(|id| self.item(id))\n                    .is_some_and(|parent| matches!(parent.kind, Kind::Hole { .. }));\n            self.history_recipe(item.id, need_names, omitted)",
  "            // MUTANT M6: main's nested recipe, untagged unless the parent is a Hole\n            let _ = omitted;\n            let need_names = self.parent_of(item.id).and_then(|id| self.item(id))\n                    .is_some_and(|parent| matches!(parent.kind, Kind::Hole { .. }));\n            if need_names { self.tagged_solid_of(item.id) } else { self.solid_of(item.id) }")],
 'R1-twice-said': [(C,'                return Some(format!("{} failed. {detail}", self.doc.item(id)?.name));',
   '                return Some(format!("{}. {detail}", error.message.trim_end_matches(\'.\'))); // MUTANT R1')],
 'R4-copy-named-by-slot': [(H,"        if self.seed_positions.is_empty() {\n            return self.point.map(|point| format!(\"the hole at point {point}\"));",
   "        if true { // MUTANT R4\n            return self.point.map(|point| format!(\"the hole at point {point}\"));")],
 'R5-pattern-words-for-own-point': [(H,'"lands off the part and removes nothing: move the sketch point onto the part"',
   '"lands off the part and removes nothing: check the pattern\'s spacing, count or plane" /* MUTANT R5 */')],
}
WHICH={'R1-twice-said':['app'],'R4-copy-named-by-slot':['model','app'],'R5-pattern-words-for-own-point':['model','app'],'M6-untagged-nested-recipe':['model','app']}
env=dict(os.environ,CARGO_BUILD_JOBS='6')
def build(args):
    r=subprocess.run(['cargo','test','--release','--offline','--no-run','--message-format=json']+args,cwd=SRC,env=env,capture_output=True,text=True)
    exe=[json.loads(l).get('executable') for l in r.stdout.splitlines() if l.startswith('{') and json.loads(l).get('executable')]
    return r, exe
for name in (sys.argv[1:] or M):
    edits=M[name]
    for f,old,new in edits:
        code=(ROOT/f).read_text(); assert code.count(old)==1,(name,f,code.count(old))
        (SRC/f).write_text(code.replace(old,new))
    for which in WHICH.get(name,['model']):
        args=['-p','solid-model','--test','hole_copies'] if which=='model' else ['-p','solid','--bin','solid']
        r,exe=build(args)
        print(name,which,'build exit',r.returncode,exe,flush=True)
        if r.returncode: print(r.stderr[-3000:],flush=True)
        elif exe: shutil.copyfile(exe[-1],BIN/f'{name}-{which}'); os.chmod(BIN/f'{name}-{which}',0o755)
    for f,_,_ in edits: shutil.copyfile(ROOT/f,SRC/f)
print('restored:', subprocess.run(['diff','-rq',str(ROOT/'crates'),str(SRC/'crates')],capture_output=True,text=True).stdout[:300], subprocess.run(['diff','-rq',str(ROOT/'app'),str(SRC/'app')],capture_output=True,text=True).stdout[:300],flush=True)
