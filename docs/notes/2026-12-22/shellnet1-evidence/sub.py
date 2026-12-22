from pathlib import Path
p=Path('vendor/csg_brep_model/src/ops/bernstein.rs')
s=p.read_text()
i=s.index('    pub(super) fn split_u')
j=s.index('    pub(super) fn clip',i)
k=s.index('}\n\nimpl Bern2 {')
s=s[:k]+s[i:j].replace('s: f64','s: T').replace('t: f64','t: T').replace('vec![0.0;','vec![T::from(0.0);').replace('(1.0 -','(T::from(1.0) -')+s[k:i]+s[j:]
p.write_text(s)
p=Path('vendor/csg_brep_model/src/ops/cone_net.rs')
s=p.read_text()
i=s.index('        let numerator = cross')
s=s[:i]+'''        let [x, y, z] = cross(&j, &v);
        let angle = angle_ratio(&[x, y, z, dot(&j, &v)], 2)?;
        let bound = I::from(angle) + turn;
        bound.1.is_finite().then_some((dist.1, bound.1))
    }
}

// Near the limit a single coefficient can give a loose enclosure (e.g.
// the post at Y=4e6). Halve the residual polynomials, leaving the face
// width and all budgets unchanged. Two rounds mean at most 16 leaves.
fn angle_ratio(polys: &[Poly;4], depth: usize) -> Option<f64> {
    let [x,y,z,d] = polys;
    let mut angle = 0f64;
    for (k, &denom) in d.c.iter().enumerate() {
        if !(denom.0 > 0.) {return None}
        let [a,b,c] = [x,y,z].map(|p|I::from(p.c[k].abs_max()));
        let norm = (a*a+b*b+c*c).1.sqrt().next_up();
        angle = angle.max((I::from(norm)/denom).1);
    }
    if depth == 0 || angle <= super::ANGLE {return Some(angle)}
    let halves = polys.each_ref().map(|p|p.split_u(I::from(0.5)));
    let mut refined = 0f64;
    for right in [false,true] {
        let parts = halves.each_ref().map(|(a,b)| if right {b}else{a});
        let [(a,b),(c,d),(e,f),(g,h)] = parts.map(|p|p.split_v(I::from(0.5)));
        for child in [[a,c,e,g],[b,d,f,h]] {
            refined=refined.max(angle_ratio(&child,depth-1)?);
        }
    }
    Some(refined.min(angle))
}
'''
p.write_text(s)
