import sys
root='/Users/edwardtan/git/solid-new/.worktrees/v018/'
f='crates/engine/src/exact/recipe.rs'
M={
 'NOTURN':[("    if scale != [1.; 3] {\n        let Some(turn)","    if scale != [1.; 3] && false {\n        let Some(turn)"),
           ("    if at == [0.; 3] && rotate == [0.; 3] {\n        return Ok(source);","    if at == [0.; 3] && rotate == [0.; 3] && scale == [1.; 3] {\n        return Ok(source);")],
 'XTURN':[("        [-1., 1., -1.] => Some([0., 180., 0.]),","        [-1., 1., -1.] => Some([180., 0., 0.]),")],
}
s=open(root+f).read()
for a,b in M[sys.argv[1]]:
    assert a in s,a; s=s.replace(a,b,1)
open(root+f,'w').write(s)
