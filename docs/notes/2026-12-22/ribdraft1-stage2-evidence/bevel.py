import os
from pathlib import Path
p=Path(os.environ['P'])/'mitres_trial.rs'
s=p.read_text()
s=s.replace('pub(super) fn cutter(','''// A convex bevel can disappear before any other change of topology.
// If its normal is a positive combination of the two adjoining support
// normals, the intersection of their shifted half-spaces puts an upper
// bound on the height along the bevel normal. Drop the bevel only when
// that bound proves it redundant, never on the strength of its width.
fn redundant(faces:&[Face],incident:&[Vec<usize>],vertices:&[Vec3d],stop:&dyn Fn()->bool)->Option<Vec<Option<[usize;2]>>> {
    let mut supports=vec![];
    for f in faces {
        if stop(){return None}
        supports.push(vertices.iter().all(|&p| f.height(p)<=EPS));
    }
    if supports.iter().all(|&s|s){return None}
    let mut removed=vec![None;faces.len()];
    for (i,f) in faces.iter().enumerate(){
        if stop(){return None}
        if !supports[i] || f.shift==0. {continue}
        let mut neighbours=BTreeSet::new();
        for &(a,b) in &f.edges {
            for &j in &incident[a]{
                if j!=i && supports[j] && incident[b].contains(&j){neighbours.insert(j);}
            }
        }
        'pairs: for &j in &neighbours {
            for &k in neighbours.range(..j){
                let (a,b)=(&faces[j],&faces[k]);
                let (u,v)=(a.normal,b.normal);
                let cross=u.cross(v);
                let d=cross.length_sq();
                if d<1e-12 {continue}
                let x=f.normal.cross(v).dot(cross)/d;
                let y=u.cross(f.normal).dot(cross)/d;
                if x<=0. || y<=0. || (f.normal-u*x-v*y).length()>1e-12 {continue}
                let limit=x*(-a.height(f.point)-a.shift)+y*(-b.height(f.point)-b.shift);
                if limit<= -f.shift {
                    removed[i]=Some([j,k]);
                    break 'pairs
                }
            }
        }
    }
    Some(removed)
}

pub(super) fn cutter(''')
s=s.replace('for face in &faces {\n        for &(a, _) in &face.edges {\n            incident[a].push(face);','for (j,face) in faces.iter().enumerate() {\n        for &(a, _) in &face.edges {\n            incident[a].push(j);')
s=s.replace('    let mut concave = false;', '''    let removed=redundant(&faces,&incident,&vertices,stop)?;
    let mut corners=BTreeMap::new();''')
s=s.replace('let q = corner(p, incident[i].as_slice().try_into().ok()?)?;\n        for face in &faces {','''// The two ends of a vanished bevel edge now share the
        // intersection of the same three planes.
        let mut planes = BTreeSet::new();
        for &j in &incident[i] {
            if let Some(pair)=removed[j]{planes.extend(pair)}else{planes.insert(j);}
        }
        let key:[usize;3]=planes.into_iter().collect::<Vec<_>>().try_into().ok()?;
        let sides=key.map(|j|&faces[j]);
        let p=if incident[i].iter().any(|&j|removed[j].is_some()){
            let [a,b,c]=sides;
            let (u,v,w)=(a.normal,b.normal,c.normal);
            let det=u.dot(v.cross(w));
            if det.abs()<1e-9{return None}
            p-(v.cross(w)*a.height(p)+w.cross(u)*b.height(p)+u.cross(v)*c.height(p))/det
        }else{p};
        if let Some(&index)=corners.get(&key) {
            if p.distance(original[index as usize])>EPS{return None}
            moved[i]=Some(index);
            continue
        }
        let q = corner(p,sides)?;
        for (j,face) in faces.iter().enumerate() {''')
s=s.replace('            concave |= a > EPS;', '''            if removed[j].is_some(){
                if b>EPS{return None}
                continue
            }''')
s=s.replace('        moved[i] = Some(out.add_vertex(q));','''        let index=out.add_vertex(q);
        moved[i] = Some(index);
        corners.insert(key,index);''')
s=s.replace('    if !concave {\n        return None;\n    }','')
s=s.replace('    for face in faces {\n        if stop()', '    for (j,face) in faces.into_iter().enumerate() {\n        if removed[j].is_some(){continue}\n        if stop()')
s=s.replace('            if ring.len() < 3 {','''            ring.dedup();
            if ring.first()==ring.last(){ring.pop();}
            if ring.len() < 3 {''')
p.with_name('updated.rs').write_text(s)
