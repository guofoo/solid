use makepad_csg_mesh::TriMesh;
use makepad_csg_math::dvec3;
use std::hint::black_box;
const EPS:f64=1e-8;
struct BuildError;
impl BuildError {fn new(_:&str)->Self{BuildError}}
fn old_closed(shell: &TriMesh) -> bool {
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

use std::collections::{HashMap, HashSet};

// Vertex indices in the original mesh and the incident triangle.
type Edge = (usize, usize, usize);

fn closed(mesh: &TriMesh) -> bool {
    if mesh.triangles.is_empty() {
        return false;
    }
    // Boolean triangles can have separate indices at the same point.
    // Preserve every distinct position here, however short the edge.
    let mut ids = HashMap::new();
    let exact: Vec<_> = mesh
        .vertices
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let key = [p.x, p.y, p.z].map(|x| if x == 0. { 0 } else { x.to_bits() });
            *ids.entry(key).or_insert(i)
        })
        .collect();
    let mut edges = Vec::with_capacity(mesh.triangles.len() * 3);
    for (i, t) in mesh.triangles.iter().enumerate() {
        let [a, b, c] = t.map(|v| exact[v as usize]);
        if a == b || b == c || c == a {
            return false;
        }
        edges.extend([(a, b, i), (b, c, i), (c, a, i)]);
    }
    let mut sheets = Sheets {
        parent: (0..mesh.triangles.len()).collect(),
        contacts: vec![],
    };
    let mut boundary = sheets.pair(edges);
    if !boundary.is_empty() {
        // Half the old grid pitch at unit scale, as a fraction of the
        // longest side. Only the unmatched uses go near a tolerance.
        let bounds = mesh.bounding_box();
        let d = bounds.max - bounds.min;
        let reach = 5e-9 * d.x.max(d.y).max(d.z);
        if !weld(mesh, &exact, &mut boundary, reach) {
            return false;
        }
        let left = sheets.pair(boundary);
        if !left.is_empty() && !sheets.pair(split_seams(mesh, left, reach)).is_empty() {
            return false;
        }
    }
    sheets.contacts_close()
}

struct Sheets {
    parent: Vec<usize>,
    contacts: Vec<Edge>,
}

impl Sheets {
    fn root(&mut self, mut i: usize) -> usize {
        while self.parent[i] != i {
            self.parent[i] = self.parent[self.parent[i]];
            i = self.parent[i];
        }
        i
    }

    // Ordinary pairs join triangles. A line shared by two touching
    // posts has multiple pairs: keep them apart until we know the sheets.
    fn pair(&mut self, mut edges: Vec<Edge>) -> Vec<Edge> {
        let key = |&(a, b, _): &Edge| (a.min(b), a.max(b));
        edges.sort_unstable_by_key(key);
        let mut left = vec![];
        for group in edges.chunk_by(|a, b| key(a) == key(b)) {
            let forward = group.iter().filter(|&&(a, b, _)| a < b).count();
            if forward == 0 || forward == group.len() {
                left.extend_from_slice(group);
            } else if group.len() == 2 {
                let u = self.root(group[0].2);
                self.parent[u] = self.root(group[1].2);
            } else {
                self.contacts.extend_from_slice(group);
            }
        }
        left
    }

    fn contacts_close(mut self) -> bool {
        let mut uses = HashSet::new();
        for (a, b, i) in std::mem::take(&mut self.contacts) {
            if !uses.insert((a, b, self.root(i))) {
                return false;
            }
        }
        uses.iter().all(|&(a, b, sheet)| uses.contains(&(b, a, sheet)))
    }
}

// Search neighbouring cells as well: a cell boundary must not decide
// whether two ends meet. Never discard an unmatched edge that collapses.
fn weld(mesh: &TriMesh, exact: &[usize], edges: &mut [Edge], reach: f64) -> bool {
    // Two ends of a real, paired edge might both be on the boundary
    // of a different seam. They must remain distinct there too.
    let mut distinct = HashSet::new();
    for t in &mesh.triangles {
        let [a, b, c] = t.map(|i| exact[i as usize]);
        for (u, v) in [(a, b), (b, c), (c, a)] {
            if mesh.vertices[u].distance(mesh.vertices[v]) <= reach {
                distinct.insert((u.min(v), u.max(v)));
            }
        }
    }
    let origin = mesh.bounding_box().min;
    let mut cells = HashMap::<[i64; 3], Vec<usize>>::new();
    let mut found = HashMap::new();
    let mut vertex = |i: usize| {
        *found.entry(i).or_insert_with(|| {
            let p = mesh.vertices[i];
            let v = p - origin;
            let [x, y, z] = [v.x, v.y, v.z].map(|c| (c / reach).floor() as i64);
            for a in x - 1..=x + 1 {
                for b in y - 1..=y + 1 {
                    for c in z - 1..=z + 1 {
                        if let Some(bucket) = cells.get(&[a, b, c]) {
                            for &j in bucket {
                                if p.distance(mesh.vertices[j]) <= reach && !distinct.contains(&(i.min(j), i.max(j))) {
                                    return j;
                                }
                            }
                        }
                    }
                }
            }
            cells.entry([x, y, z]).or_default().push(i);
            i
        })
    };
    for (a, b, _) in edges {
        *a = vertex(*a);
        *b = vertex(*b);
        if a == b {
            return false;
        }
    }
    true
}

// The graph may return a Boolean wall or a sampled cavity. Neither
// interface promises matching subdivisions at a seam. At a T, compare
// the long edge as consecutive directed intervals. Each interval still
// needs its own opposite. This does not alter the displayed triangles.
fn split_seams(mesh: &TriMesh, edges: Vec<Edge>, reach: f64) -> Vec<Edge> {
    let mut ends = HashSet::new();
    for &(a, b, _) in &edges {
        ends.extend([a, b]);
    }
    // Index the boundary by each axis so a long rim with many short
    // edges does not scan every other vertex for each interval.
    let coord = |i: usize, k: usize| {
        let p = mesh.vertices[i];
        [p.x, p.y, p.z][k]
    };
    let sorted = [0, 1, 2].map(|k| {
        let mut ids: Vec<_> = ends.iter().copied().collect();
        ids.sort_unstable_by(|&i, &j| coord(i, k).total_cmp(&coord(j, k)));
        ids
    });
    let mut pieces = vec![];
    for (a, b, face) in edges {
        let start = mesh.vertices[a];
        let delta = mesh.vertices[b] - start;
        let mut cuts = vec![];
        let axis = (0..3)
            .max_by(|&i, &j| {
                let span = |k| (coord(a, k) - coord(b, k)).abs();
                span(i).total_cmp(&span(j))
            })
            .unwrap();
        let (u, v) = (coord(a, axis), coord(b, axis));
        let ids = &sorted[axis];
        let lo = ids.partition_point(|&i| coord(i, axis) < u.min(v) - reach);
        let hi = ids.partition_point(|&i| coord(i, axis) <= u.max(v) + reach);
        for &i in &ids[lo..hi] {
            if i == a || i == b {
                continue;
            }
            let v = mesh.vertices[i] - start;
            let t = v.dot(delta) / delta.dot(delta);
            if t > 0. && t < 1. && v.distance(delta * t) <= reach {
                cuts.push((t, i));
            }
        }
        cuts.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let mut prev = a;
        for (_, i) in cuts {
            pieces.push((prev, i, face));
            prev = i;
        }
        pieces.push((prev, b, face));
    }
    pieces
}
fn check_volume(source: &TriMesh, shell: &TriMesh) -> Result<(), BuildError> {
    if !closed(shell) {
        return Err(BuildError::new("The shell walls do not close. Change the thickness or choose another opening."));
    }
    let origin = source.bounding_box().min;
    let volume = |mesh: &TriMesh| mesh.triangles.iter().map(|t| {
        let [a, b, c] = t.map(|i| mesh.vertices[i as usize] - origin);
        a.dot((b-a).cross(c-a))
    }).sum::<f64>() / 6.;
    let material = volume(shell);
    if material > 0. && material < volume(source) { return Ok(()); }
    Err(BuildError::new("The shell must leave a cavity and some material. Reduce its thickness."))
}

fn tetra(k:f64)->TriMesh{
 let mut m=TriMesh::new();
 m.vertices=vec![dvec3(0.,0.,0.),dvec3(0.,0.,k),dvec3(k,0.,0.),dvec3(0.,k,0.)];
 m.triangles=vec![[0,2,1],[0,1,3],[1,2,3],[0,3,2]];m
}
fn main(){
 for k in [0.01,1.,100.,1000.,4000.]{
 let reach=k*5e-9;
 let mut stock=tetra(20.*k);
 for v in &mut stock.vertices{*v=*v-dvec3(3.*k,3.*k,3.*k);}
 for t in ["ok","missing","slit-in","slit-out","rim","threeway","reorder","T","T-gap","T-short","fin","duplicate","reversed","two-posts","open-third","external-reverse","flat-extra","tiny-hole","tiny-side","tiny-seam","tiny-seam-out"] {
 let mut m=tetra(k);
 match t{
 "missing"=>{m.triangles.pop();},
 "slit-in"|"slit-out"|"rim"=>{let gap=reach*match t{"slit-in"=>0.99,"slit-out"=>1.01,_=>4.};
 m.vertices.push(dvec3(0.,gap,0.));m.triangles[0][0]=4;},
 "threeway"|"reorder"=>{m.vertices.push(dvec3(-0.8*reach,0.,0.));m.vertices.push(dvec3(0.8*reach,0.,0.));m.triangles[1][0]=4;m.triangles[3][0]=5;
 if t=="reorder"{m.vertices.swap(0,4);m.triangles[0][0]=4;m.triangles[1][0]=0;}},
 "T"|"T-gap"|"T-short"=>{m.vertices.push(dvec3(0.,if t=="T-gap"{1.1*reach}else{0.},if t=="T-short"{0.2*reach}else{0.5*k}));m.triangles[0]=[0,2,4];m.triangles.push([4,2,1]);},
 "fin"=>{m.vertices.push(dvec3(-k,0.,0.));m.triangles.push([0,1,4]);},
 "duplicate"=>m.triangles.push(m.triangles[0]),
 "reversed"=>m.triangles[0].swap(1,2),
 "two-posts"|"open-third"=>{m.vertices.extend([dvec3(-k,0.,0.),dvec3(0.,-k,0.)]);m.triangles.extend([[0,4,1],[0,1,5],[1,4,5],[0,5,4]]);
 if t=="open-third"{m.vertices.extend([dvec3(-k,2.*k,0.),dvec3(-2.*k,k,0.)]);m.triangles.extend([[0,6,1],[0,1,7],[1,6,7]]);}},
 "external-reverse"|"flat-extra"=>{let n=tetra(k*0.5);m.vertices.extend(n.vertices.iter().map(|p|*p+dvec3(2.*k,0.,0.)));
 if t=="flat-extra"{m.triangles.extend([[4,5,6],[6,5,4]]);}else{for [a,b,c] in n.triangles{m.triangles.push([a+4,c+4,b+4]);}}},
 "tiny-hole"=>{m.vertices.push(dvec3(0.5*k,0.,reach*0.9));m.triangles[0]=[0,4,1];m.triangles.push([4,2,1]);},
 "tiny-side"|"tiny-seam"|"tiny-seam-out"=>{m.vertices[2].x=reach*0.25;
 if t!="tiny-side"{m.vertices.push(dvec3(0.,0.,k+reach*if t=="tiny-seam"{0.8}else{1.2}));m.triangles[0][2]=4;}},
 _=>{}
 }
 println!("{} {} {} {} {}",k,t,old_closed(&m),closed(&m),check_volume(&stock,&m).is_ok());
 }}
 for (v,e,span) in [(0.0005,0.,None),(500.,200.,None),(5.,4.,None),(-5.,4.,Some(11.)),(5.,4.,Some(10.)),(5.,4.,Some(10.00001)),(0.00049999,0.,None)]{
 let a=solid_engine::Bounded{value:v,error:e};
 println!("value {v} {e} {span:?} step {} -> {:?}",solid_engine::shown_step(e),a.readable(span));
 }
 let f="docs/notes/2026-12-05/review-w-work/parts/shelled-fillet.solid";
 let doc=solid_model::Document::from_json(&std::fs::read_to_string(f).unwrap()).unwrap();
 use solid_engine::Engine;
 let mesh=solid_engine::MeshEngine::mesh_only().build(&doc.tagged_solid_of(3).unwrap()).unwrap();
 let mut m=TriMesh::new();
 for (_,tri) in mesh.face_triangles(){let i=m.vertices.len() as u32;for [x,y,z] in tri{m.vertices.push(dvec3(x,y,z));}m.triangles.push([i,i+1,i+2]);}
 extern "C" {fn clock()->i64;}
 for kind in ["paired","one missing"]{
 if kind=="one missing"{m.triangles.pop();}
 for (version,run) in [("old",old_closed as fn(&TriMesh)->bool),("new",closed)]{
 let result=run(&m);
 let mut counts=vec![];
 for _ in 0..5{let start=unsafe{clock()};black_box(run(black_box(&m)));counts.push(unsafe{clock()}-start);}
 counts.sort();println!("cost {} {} {} {} {} {:?}",kind,version,m.vertices.len(),m.triangles.len(),result,counts);
 }}
}
