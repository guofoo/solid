use makepad_csg_mesh::TriMesh;
const EPS:f64=1e-8;
fn closed(shell: &TriMesh) -> bool {
    use std::collections::{HashMap, HashSet};
    let origin = shell.bounding_box().min;
    let mut ids = HashMap::new();
    let welded: Vec<_> = shell.vertices.iter().map(|&p| {
        let v = p - origin;
        let key = [v.x, v.y, v.z].map(|x| (x / EPS).round() as i64);
        let next = ids.len();
        *ids.entry(key).or_insert(next)
    }).collect();
    let mut edges = HashMap::with_capacity(shell.triangles.len() * 3);
    let mut contacts = HashSet::new();
    let mut extra = Vec::new();
    for (i, tri) in shell.triangles.iter().enumerate() {
        let [a, b, c] = tri.map(|i| welded[i as usize]);
        for (u, v) in [(a,b), (b,c), (c,a)] {
            if u == v { return false; }
            if let Some(previous) = edges.insert((u,v), i) {
                contacts.insert((u.min(v), u.max(v)));
                extra.push((u,v,previous));
            }
        }
    }
    if edges.is_empty() || edges.keys().any(|&(a,b)| !edges.contains_key(&(b,a))) { return false; }
    if contacts.is_empty() { return true; }

    // Two posts touching along a line have two distinct topological
    // edges there. Connect triangles across ordinary edges only. A
    // duplicate use within either sheet is still non-manifold.
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let mut parent: Vec<_> = (0..shell.triangles.len()).collect();
    for (&(a,b), &i) in &edges {
        if a < b && !contacts.contains(&(a,b)) {
            let u = root(&mut parent, i);
            let v = root(&mut parent, edges[&(b,a)]);
            parent[u] = v;
        }
    }
    for (a,b) in contacts {
        extra.extend([(a,b,edges[&(a,b)]), (b,a,edges[&(b,a)])]);
    }
    let mut uses = HashSet::new();
    extra.into_iter().all(|(a,b,i)| uses.insert((a,b,root(&mut parent,i))))
        && uses.iter().all(|&(a,b,sheet)| uses.contains(&(b,a,sheet)))
}


fn main(){
 for scale in [0.01,1.,100.]{
 for typ in ["tet","split","two","three","flat","double","weld","gap","collapse","inverted"]{
 let mut m=TriMesh::new();
 let mut points=vec![[0.,0.,0.],[0.,0.,1.],[1.,0.,0.],[0.,1.,0.]];
 let mut triangles=vec![[0,2,1],[0,1,3],[1,2,3],[0,3,2]];
 match typ{
 "split"=>{points.push([0.,0.,0.5]);triangles[0]=[0,2,4];triangles.push([4,2,1]);},
 "two"|"three"=>{points.extend([[-1.,0.,0.],[0.,-1.,0.]]);triangles.extend([[0,4,1],[0,1,5],[1,4,5],[0,5,4]]);
 if typ=="three"{points.extend([[-1.,2.,0.],[-2.,1.,0.]]);triangles.extend([[0,6,1],[0,1,7],[1,6,7],[0,7,6]]);}},
 "flat"=>{triangles=vec![[0,2,1],[0,1,2]];},
 "double"=>{triangles.extend(triangles.clone());},
 "weld"|"gap"=>{points.push([if typ=="weld"{0.4e-8}else{0.6e-8},0.,0.]);triangles[0][0]=4;},
 "collapse"=>points[2][0]=0.4e-8,
 "inverted"=>{for t in &mut triangles{t.swap(1,2);}},
 _=>{}}
 m.vertices=points.iter().map(|a|makepad_csg_math::dvec3(a[0]*scale,a[1]*scale,a[2]*scale)).collect();
 m.triangles=triangles;
 println!("{typ} {scale} {}",closed(&m));
 }}}
