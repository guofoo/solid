import sys
root='/Users/edwardtan/git/solid-new/.worktrees/v018/crates/engine/src/'
M={
 'STEPFAILS':[('bindings.rs',"                crate::hole_copies::Begins::InAir => (Some(begin), None, false),","                crate::hole_copies::Begins::InAir => return Err(BuildError::about_feature(&label, \"a copy over a step\")),")],
 'FROMSTEP':[('hole_shape.rs',"                            (begin, n, 0.)\n","                            { let below = line(begin, n)?.into_iter().filter(|(t, f)| *t < 0. && dot(f.normal, n) > 0.).max_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, f)| f.point).unwrap_or(begin); (below, n, 0.) }\n")],
 'INSIDEAIR':[('hole_copies.rs',"        (None, Some((_, true))) => Begins::InMaterial,","        (None, Some((_, true))) => Begins::InAir,")],
 'NOSEAT':[('bindings.rs',"        if seated && !on_face {","        if false && seated && !on_face {"),('hole_shape.rs',"                            if recess.is_some() { return Err(BuildError::new(format!(","                            if false && recess.is_some() { return Err(BuildError::new(format!(")],
 'SKETCHFAILS':[('sketch_holes.rs',"Ok(None) if self.points.len() > 1 => {","Ok(None) if false => {")],
 'NARROW':[('hole_copies.rs',"    Solid::Placed { solid: Box::new(Solid::Cylinder { radius, top_radius: radius, height }), position, rotation }","    Solid::Placed { solid: Box::new(Solid::Cylinder { radius: radius - 1e-4, top_radius: radius - 1e-4, height }), position, rotation }")],
 'LEGACY2MM':[('hole_copies.rs',"pub(crate) const ON_FACE: f64 = 1e-6;","pub(crate) const ON_FACE: f64 = 2.0;")],
 'WIDE001':[('hole_copies.rs',"pub(crate) const ON_FACE: f64 = 1e-6;","pub(crate) const ON_FACE: f64 = 0.01;")],
}
for f,a,b in M[sys.argv[1]]:
    s=open(root+f).read(); assert a in s,(sys.argv[1],a[:60]); open(root+f,'w').write(s.replace(a,b,1))
