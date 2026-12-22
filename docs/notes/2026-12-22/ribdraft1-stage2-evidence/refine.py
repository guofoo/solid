from pathlib import Path
import os
p=Path(os.environ["P"])/'mitres.rs'
s=p.read_text().replace('BTreeMap, HashSet','BTreeMap, BTreeSet, HashSet').replace('BTreeMap<(usize,usize), ()>','BTreeSet<(usize,usize)>').replace('edges:BTreeMap::new()','edges:BTreeSet::new()').replace('face.edges.remove(&(b,a)).is_none() && face.edges.insert((a,b),()).is_some()', '!face.edges.remove(&(b,a)) && !face.edges.insert((a,b))').replace('face.edges.keys()', '&face.edges').replace('face.edges.into_keys()','face.edges')
s=s.replace('pub(super) fn cutter(stock:&TriMesh,t:f64,opened:&HashSet<usize>,stop:&dyn Fn()->bool)->Option<TriMesh>{','fn planes(stock:&TriMesh,t:f64,opened:&HashSet<usize>,stop:&dyn Fn()->bool)->Option<(Vec<Face>,Vec<Vec3d>)>{')
s=s.replace('    let mut incident=', '''    Some((faces,vertices))
}

pub(super) fn cutter(stock:&TriMesh,t:f64,opened:&HashSet<usize>,stop:&dyn Fn()->bool)->Option<TriMesh>{
    let (faces,vertices)=planes(stock,t,opened,stop)?;
    let mut incident=''')
s=s.replace('let mut concave=false;', 'let mut concave=false;\n    let mut original=vec![];')
s=s.replace('moved[i]=Some(out.add_vertex(q));','moved[i]=Some(out.add_vertex(q));\n        original.push(p);')
s=s.replace('if !concave {return None}', '''if !concave {return None}
    let mut edges=vec![];''')
s=s.replace('            loops.push(ring);','''            for (&a,&b) in ring.iter().zip(ring.iter().cycle().skip(1)){
                if a<b {edges.push((a as usize,b as usize));}
            }
            loops.push(ring);''')
s=s.replace('    closed(&out).then_some(out)','''    if !closed(&out) {return None}
    // A first contact can also occur between two skew edges without
    // any endpoint crossing a plane. Their directions stay fixed.
    for (i,&(a,b)) in edges.iter().enumerate(){
        if stop(){return None}
        let u=(original[b]-original[a]).normalize();
        for &(c,d) in &edges[..i]{
            if [c,d].contains(&a)||[c,d].contains(&b){continue}
            let v=(original[d]-original[c]).normalize();
            let axis=u.cross(v);
            if axis.length_sq()<1e-18{continue}
            let before=(original[c]-original[a]).dot(axis);
            let after=(out.vertices[c]-out.vertices[a]).dot(axis);
            if before*after>=0. && after.abs()>EPS*axis.length(){continue}
            // Coplanar edges of the same face are covered by the
            // vertex-plane checks. For others, only test segments
            // whose projections overlap on both in-plane axes.
            if before.abs()<=EPS*axis.length() && after.abs()<=EPS*axis.length(){continue}
            let apart=|p:&[Vec3d],a:usize,b:usize,c:usize,n:Vec3d|{
                let x=(p[a]-p[c]).dot(n); let y=(p[b]-p[c]).dot(n);
                x*y>0.
            };
            if !apart(&original,a,b,c,v.cross(axis)) && !apart(&original,c,d,a,u.cross(axis)){return None}
        }
    }
    Some(out)''')
s=s.replace('fn fill(out:&mut TriMesh,n:Vec3d,mut rings:Vec<Vec<u32>>)', 'fn fill(out:&mut TriMesh,n:Vec3d,rings:Vec<Vec<u32>>)')
s=s[:s.index('    let mut loops:Vec<_>=rings')]+'''    let mut ids=BTreeMap::new();
    let mut loops=Vec::new();
    for ring in rings{
        let mut points=Vec::new();
        for k in ring{
            let d=out.vertices[k as usize]-p;
            let xy=[u.dot(d),v.dot(d)];
            if ids.insert(xy.map(f64::to_bits),k).is_some(){return None}
            points.push(xy);
        }
        loops.push(points);
    }
    let mut count=0;
    for region in region::regions_from_loops(loops){
        let (points,triangles)=region.triangulate();
        count+=points.len();
        if triangles.len()+2!=points.len()+2*region.holes.len() {return None}
        for tri in triangles{
            let [a,b,c]=tri.map(|i|ids[&points[i as usize].map(f64::to_bits)]);
            out.add_triangle(a,b,c);
        }
    }
    (count==ids.len()).then_some(())
}
'''
p.write_text(s.replace('use makepad_csg_cad::{region, Region};','use makepad_csg_cad::region;'))
