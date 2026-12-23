//! Shell documents at the scale where the old Difference could merge
//! the cutter into the stock, or tilt one side of a thin slab.
use solid_engine::{shown_step, Engine, FacePick, Mesh, MeshEngine};
use solid_model::{Document, Shape, ShapeKind};

fn face(size: [f64; 3], i: usize) -> FacePick {
    let mut point = [0.; 3];
    let mut normal = [0.; 3];
    normal[i / 2] = if i % 2 == 0 { 1. } else { -1. };
    point[i / 2] = normal[i / 2] * size[i / 2] / 2.;
    FacePick { point, normal }
}

fn measures(mesh: &Mesh, v: f64, a: f64, case: &str) {
    println!("HAND\t{v}\t{a}\t{case}");
    for (name, m, hand) in [
        ("volume", mesh.shown_volume(0.), v),
        ("area", mesh.shown_area(0.), a),
    ] {
        // Very coarse finish steps can round to zero. Properties hides that number.
        assert_eq!(m.readable(None).is_some(), m.shown() > 0.);
        let written = format!("{:.3}", m.shown()).parse::<f64>().unwrap();
        let step = shown_step(m.error);
        assert!(
            (written - hand).abs() <= step + 1e-8,
            "{case} {name} {written}, expected {hand} step {step}"
        );
        // A billion-mm span loses several parts per million of a 0.05 mm
        // gap in the tetrahedron sum. Test the planes independently below.
        let tolerance = if v > 1e17 && name == "volume" {
            5e-6
        } else {
            1e-6
        };
        assert!(
            (m.value / hand - 1.).abs() <= tolerance,
            "{case} raw {name} {} expected {hand}",
            m.value
        );
    }
}

fn block(size: [f64; 3], t: f64, mask: usize) {
    let [width, height, depth] = size;
    let mut doc = Document::new();
    let id = doc.add(ShapeKind::Box);
    doc.set_shape(
        id,
        Shape::Box {
            width,
            height,
            depth,
        },
    );
    let open = |i: usize| mask & (1 << i) != 0;
    let picks = (0..6).filter(|&i| open(i)).map(|i| face(size, i)).collect();
    let shell = doc.shell_faces(id, t, picks).unwrap();
    let saved = Document::from_json(&doc.to_json()).unwrap();
    let recipe = saved.tagged_solid_of(shell).unwrap();
    let kept = [0, 1, 2].map(|i| (2 * i..2 * i + 2).filter(|&j| !open(j)).count() as f64);
    let inner = [0, 1, 2].map(|i| size[i] - kept[i] * t);
    // Count nonoverlapping slabs to avoid subtracting nearly equal cubes.
    let v =
        t * (kept[0] * height * depth + kept[1] * inner[0] * depth + kept[2] * inner[0] * inner[1]);
    let mut a = 0.;
    for i in 0..3 {
        let j = (i + 1) % 3;
        let k = (i + 2) % 3;
        a += 2. * (size[j] * size[k] + (kept[i] - 1.) * inner[j] * inner[k]);
    }
    let case = format!("size={size:?} t={t} mask={mask}");
    for mut engine in [
        MeshEngine::mesh_only(),
        MeshEngine::for_command(),
        MeshEngine::new(),
    ] {
        let mesh = engine.record(&recipe).unwrap();
        measures(&mesh, v, a, &case);
        let mut walls = [[false; 2]; 6];
        for (_, tri) in mesh.face_triangles() {
            for (i, wall) in walls.iter_mut().enumerate() {
                if open(i) {
                    continue;
                }
                let sign = face(size, i).normal[i / 2];
                for (j, offset) in [0., t].into_iter().enumerate() {
                    let plane = size[i / 2] / 2. - offset;
                    wall[j] |= tri.iter().all(|p| (sign * p[i / 2] - plane).abs() < 1e-6);
                }
            }
        }
        for (i, pair) in walls.iter().enumerate() {
            assert!(
                open(i) || *pair == [true, true],
                "{case} face {i} outer and inner {pair:?}"
            );
        }
    }
}

#[test]
fn large_blocks_keep_both_skins() {
    for (height, t) in [
        (120000001., 0.06),
        (120000000., 0.06),
        (120000001., 0.05999999),
        (100000000., 0.05),
    ] {
        for mask in [13, 12, 29, 61] {
            block([1e8, height, 6e7], t, mask)
        }
    }
    for size in [[1e9; 3], [1e9, 1.2e9, 6e8]] {
        for mask in [1, 2, 4, 8, 16, 32, 3] {
            block(size, 0.05, mask)
        }
    }
}

#[test]
fn thin_slabs_stay_parallel() {
    for side in [1e6, 1e7] {
        for mask in [
            18, 1, 2, 3, 6, 9, 10, 33, 34, 7, 11, 26, 35, 38, 41, 27, 39, 43,
        ] {
            block([side, side, side / 100.], 0.05, mask)
        }
    }
}

#[test]
fn four_chamfers_survive_save_and_reopen() {
    for scale in [1., 0.1, 10.] {
        let [width, height, depth] = [80., 60., 40.].map(|v| v * scale);
        for t in [0.5_f64, 1., 2., 5.] {
            for ratio in [1., 0.2, 0.58, 0.59, 1.5, 3.] {
                let c = t * ratio;
                if depth <= 2. * t.max(c) {
                    continue;
                }
                let mut doc = Document::new();
                let id = doc.add(ShapeKind::Box);
                doc.set_shape(
                    id,
                    Shape::Box {
                        width,
                        height,
                        depth,
                    },
                );
                let edges = vec![
                    [width / 2., height / 2., 0.],
                    [0., height / 2., -depth / 2.],
                    [-width / 2., height / 2., 0.],
                    [0., height / 2., depth / 2.],
                ];
                let bevel = doc.chamfer(id, c, edges).unwrap();
                let shell = doc
                    .shell(bevel, t, Some(face([width, height, depth], 3)))
                    .unwrap();
                let saved = Document::from_json(&doc.to_json()).unwrap();
                let mesh = MeshEngine::mesh_only()
                    .record(&saved.tagged_solid_of(shell).unwrap())
                    .unwrap();
                // At depth s from the top, the section is reduced by
                // twice (b-s) in each direction until the bevel ends.
                let root = 2_f64.sqrt();
                let skin = |u: f64| {
                    let (w, h, d) = (width - 2. * u, height - u, depth - 2. * u);
                    let b = (c - (2. - root) * u).max(0.);
                    let v = w * h * d - (w + d) * b * b + 4. * b * b * b / 3.;
                    let a = 2. * (w + d) * (h - b)
                        + 2. * root * b * (w + d - 2. * b)
                        + (w - 2. * b) * (d - 2. * b);
                    (v, a, w * d)
                };
                let (v, a, b) = skin(0.);
                let (iv, ia, ib) = skin(t);
                measures(
                    &mesh,
                    v - iv,
                    a + ia + b - ib,
                    &format!("scale={scale} wall={t} c={c}"),
                );
            }
        }
    }
}

type Answer=Result<std::sync::Arc<solid_engine::Mesh>,solid_engine::BuildError>;
trait Record{
fn logged(&mut self,s:&solid_engine::Solid,_:std::time::Duration)->Answer;
fn record(&mut self,s:&solid_engine::Solid)->Answer{self.logged(s,std::time::Duration::from_secs(120))}
}
impl Record for solid_engine::MeshEngine{
fn logged(&mut self,s:&solid_engine::Solid,_:std::time::Duration)->Answer{
use solid_engine::shown_step;
let r=self.build_within(s,std::time::Duration::from_secs(120));
thread_local!{static NEXT:std::cell::Cell<usize>=std::cell::Cell::new(0);}
let key=format!("{}-{}",std::thread::current().name().unwrap_or(""),NEXT.with(|n|{n.set(n.get()+1);n.get()}));
match &r{Err(e)=>println!("REC\t{key}\tERR\t{}",e.message),Ok(m)=>{
let v=m.shown_volume(0.);let a=m.shown_area(0.);
if let Some([lo,hi])=m.exact_bounds {
 let reach=lo.iter().chain(&hi).fold(0_f64,|a,x| a.max(x.abs()));
 let half=0.5*(hi[2]-lo[2]).abs();
 let mid=0.5*(lo[2]+hi[2]);
 let (mut floor,mut ceil)=(0.,0.);
 for f in &m.face_info {
  match f.normal {
   None=>{floor+=half*f.area.abs();ceil+=half*f.area.abs();}
   Some([x,y,z]) if x==0. && y==0. =>{let q=(mid-f.middle[2]).abs()*f.area.abs()*z.abs();floor+=q;ceil+=q;}
   Some(n)=>ceil+=n[2].abs()*half*f.area.abs(),
  }
 }
 println!("[BOX]\t{key}\t{reach}\t{half}\t{floor}\t{ceil}");
}
println!("REC\t{key}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{:?}",m.exact,m.volume,m.area,v.value,a.value,shown_step(v.error),shown_step(a.error),v.error,a.error,v.readable(None),a.readable(None));}}
r
}}
