import re,sys
p='crates/engine/src/exact/finish_width.rs'
s=open(p).read()
old="""    let names = origins.face_origins(&faces);
    let face = &faces[s.face];"""
new="""    let names = origins.face_origins(&faces);
    {
        // FINISHTIE PRINT (temporary)
        let lasting = origins.lasting_faces(&faces, &names);
        let eo = super::names::EdgeOrigins::new(&edges, &lasting, &names);
        let least = all.iter().map(|a| a.width / a.need).fold(f64::INFINITY, f64::min);
        for a in &all {
            let beside = &edges[a.edge];
            let nm = match beside.faces.as_slice() {
                &[x, y] if x != y && beside.points.len() >= 2 => {
                    let (first, last) = (beside.points[0], beside.points[beside.points.len() - 1]);
                    let closed = dot(sub(first, last), sub(first, last)) < 1e-18;
                    eo.edge([x, y], &beside.points, closed).map(|(n, _, _)| n.description.clone())
                }
                _ => None,
            };
            let taken = a.edge == s.edge && a.face == s.face && a.opposite == s.opposite;
            eprintln!("FINISHTIE strip edge={} name={:?} width={:.17} need={:.17} ratio={:.17} picked={} wall={} face={} within={:.3e} {}",
                a.edge, nm, a.width, a.need, a.width / a.need, a.beside_picked, a.wall, a.face, a.width - a.need * least, if taken { "TAKEN" } else { "" });
        }
        eprintln!("FINISHTIE end");
    }
    let face = &faces[s.face];"""
assert old in s; s=s.replace(old,new)
old2="""    let Some(s) = strips.into_iter().min_by(|a, b| {"""
new2="""    let all: Vec<&Strip> = strips.iter().collect();
    let Some(s) = strips.iter().min_by(|a, b| {"""
assert old2 in s; s=s.replace(old2,new2)
open(p,'w').write(s)
