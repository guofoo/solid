"""Review R replay, step 4: put back each fault alone in the private copy (mutant/src, refreshed to d809f865); keep each test binary."""
import json, os, shutil, subprocess, sys
from pathlib import Path
ROOT=Path('/Users/edwardtan/git/solid-new/.worktrees/tester'); R=Path('/private/tmp/claude-501/s/283008210176/scratchpad/reviewR')
SRC=R/'mutant/src'; BIN=R/'mutant/bin3'; BIN.mkdir(exist_ok=True)
B='crates/engine/src/bindings.rs'; H='crates/engine/src/hole_copies.rs'; C='app/src/combine.rs'; D='crates/model/src/document.rs'; RS='crates/engine/src/exact/drill/round_seat.rs'; PT='app/src/patterns.rs'; T='crates/model/tests/hole_copies.rs'
M={
 'F1-one-sentence': [(RS,"    Ok(Err(if offset > ENTRY_MM {", "    Ok(Err(if true { SeatOn::OtherAngle /* MUTANT F1 */ } else if offset > ENTRY_MM {")],
 'F1b-inside-words': [(B,"(Begins::InMaterial, SeatOn::RoundLevel(depth)) if depth > 0. =>", "(Begins::InMaterial, SeatOn::RoundLevel(depth)) if false && depth > 0. => /* MUTANT F1b */")],
 'F2-turned-0': [(PT,'if slot > 0 && (angle == "0" || angle == "360") {', 'if false { // MUTANT F2')],
 'F3-pattern-advice': [(B,"own_sketch_point: layout.sketch_points && original,", "own_sketch_point: !repeated && !layout.points.is_empty(), // MUTANT F3")],
 'F4-edge-ending': [(H,'"would have a seat that is not whole on the round face: its ring crosses the edge of that face: it is left out"', '"would have a seat that is not whole on the round face: its ring crosses the edge of that face" /* MUTANT F4 */')],
 'F5a-close-volume-off': [(T,"let hand = 38400. - (5. * PI * 2.25 + seat.extra());\n                    assert!((mesh.volume", "let hand = 38400. - (5. * PI * 2.25 + seat.extra()) + 0.001; // MUTANT F5a\n                    assert!((mesh.volume")],
 'F5b-generator-skips': [(T,"    for &(place, repeater) in &CASES {", "    for &(place, repeater) in &CASES[1..] { // MUTANT F5b")],
}
WHICH={'F2-turned-0':['app']}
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
