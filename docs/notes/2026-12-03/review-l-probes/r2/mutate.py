import sys
root='/Users/edwardtan/git/solid-new/.worktrees/v018/crates/engine/src/'
M={
 'VOIDFAILS':[('bindings.rs',"            Some(false) => {\n","            Some(false) => {\n                if true { return Err(BuildError::about_feature(&label, \"a copy removes nothing\")); }\n")],
 'FARWALL':[('hole_shape.rs',"                    start = at.point;\n","                    let _ = at.point;\n")],
 'OVERLEAVE':[('bindings.rs',"        let removes = if off { Some(false) } else {","        let removes = if true { Some(false) } else {")],
 'UNDERLEAVE':[('bindings.rs',"            Some(false) => {\n","            Some(false) if false => {\n")],
 'LOOSE':[('combination.rs',"    let integral = if exact { (1e-9 * scale).min(5e-4) } else { 0. };","    let integral = if exact { 0.05 } else { 0. };")],
}
for f,a,b in M[sys.argv[1]]:
    s=open(root+f).read(); assert a in s,(sys.argv[1],a[:50]); open(root+f,'w').write(s.replace(a,b,1))
