import sys
root='/Users/edwardtan/git/solid-new/.worktrees/v018/'
M={
 # the landing taken out: every entry built as before
 'NOLAND':[('crates/engine/src/bindings.rs',"        let landed = if count > 1 { landing(&mesh, at, *diameter / 2., reach, along) } else { Landing::Face };","        let landed = Landing::Face; let _ = (along, reach);")],
 # a copy in a void fails the whole row
 'VOIDFAILS':[('crates/engine/src/bindings.rs',"            Landing::LeftOut(kind, reason) => {\n                keep[i] = false;","            Landing::LeftOut(kind, reason) => {\n                if kind == crate::LeftOutKind::InVoid || kind == crate::LeftOutKind::OffPart { return Err(BuildError::about_feature(&label, format!(\"Hole copy {} {reason}\", i + 1))); }\n                keep[i] = false;")],
 # a Blind copy over a hole drilled as before (from where its axis first meets material)
 'FARWALL':[('crates/engine/src/bindings.rs',"            Landing::Partly { gap } => lengths[i] = depth.map(|d| d - gap),","            Landing::Partly { gap } => { let _ = gap; }")],
 # the opposite fault: leave out any copy whose axis has no face at its point
 'OVERLEAVE':[('crates/engine/src/hole_copies.rs',"    if inside(mesh, p, drill, tol) {\n        return Landing::Face;\n    }","    if inside(mesh, p, drill, tol) {\n        return Landing::Face;\n    }\n    if true { let (k, w) = describe_void(mesh, p, drill, radius); return Landing::LeftOut(k, w); }")],
}
for f,a,b in M[sys.argv[1]]:
    s=open(root+f).read(); assert a in s,(f,a[:60]); open(root+f,'w').write(s.replace(a,b,1))
