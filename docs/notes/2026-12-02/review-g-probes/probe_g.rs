//! Review G probe: the indexed pick against a plain scan of every triangle and segment.
//! Throw-away; removed before the review ends.
use super::*;
use crate::view::replacement::{PreparedMesh, RenderMesh};

const MESHES: &str = "/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewG/meshes";

fn load(name: &str) -> MeshData {
    let bytes = std::fs::read(format!("{MESHES}/{name}")).unwrap();
    let mut at = 0usize;
    let mut u = || { let v = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()); at += 4; v };
    let mut m = MeshData::default();
    let n = u(); for _ in 0..n { m.positions.push([0; 3].map(|_| f32::from_bits(u()))); }
    let n = u(); for _ in 0..n { m.normals.push([0; 3].map(|_| f32::from_bits(u()))); }
    let n = u(); for _ in 0..n { m.indices.push(u()); }
    let n = u(); for _ in 0..n { m.edges.push([0; 2].map(|_| [0; 3].map(|_| f32::from_bits(u())))); }
    let n = u(); for _ in 0..n { m.edge_of.push(u()); }
    let n = u(); for _ in 0..n { m.face_of.push(u()); }
    m.min = [0; 3].map(|_| f32::from_bits(u()));
    m.max = [0; 3].map(|_| f32::from_bits(u()));
    m
}

const HUGE: picking::Bounds = picking::Bounds { min: [-1e30; 3], max: [1e30; 3] };

/// The same mesh with an index that culls nothing: every query returns every primitive.
fn full_scan(mesh: &MeshData) -> Arc<RenderMesh> {
    let mut cx = Cx::new(Box::new(|_, _| {}));
    let r = PreparedMesh::new(mesh).upload(&mut cx);
    let mut p = picking::Picking::new(mesh);
    p.triangles = picking::Tree::build((0..mesh.indices.len() / 3).map(|_| HUGE));
    p.edges = picking::Tree::build((0..mesh.edges.len().min(mesh.edge_of.len())).map(|_| HUGE));
    Arc::new(RenderMesh { faces: r.faces, edges: r.edges, picking: Arc::new(p) })
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn rot(deg: f64, t: V3) -> M34 {
    let (s, c) = deg.to_radians().sin_cos();
    [[c, -s, 0., t[0]], [s, c, 0., t[1]], [0., 0., 1., t[2]]]
}

#[derive(Clone, Copy, Debug)]
struct Config { view: u8, perspective: bool, wireframe: bool, section: Option<u8>, moved: bool, second: bool, orbit: (f64, f64) }

fn make(bodies: &[(u64, Arc<MeshData>, M34)], c: Config, full: bool) -> State {
    let mut s = State::default();
    s.rect.pos = dvec2(71., 13.);
    s.rect.size = dvec2(800., 600.);
    s.part_picking = true;
    for (id, mesh, m) in bodies {
        let mut cx = Cx::new(Box::new(|_, _| {}));
        let render = if full { full_scan(mesh) } else { Arc::new(PreparedMesh::new(mesh).upload(&mut cx)) };
        s.shown.push(Shown { body: SceneBody { id: *id, matrix: *m, mesh: mesh.clone(), color: [0; 3] }, render });
    }
    s.camera.set_standard(match c.view { 0 => StandardView::Front, 1 => StandardView::Top, 2 => StandardView::Right, _ => StandardView::Isometric });
    s.camera.orbit(c.orbit.0, c.orbit.1);
    if c.perspective { s.camera.toggle_perspective(); }
    s.fit_scene(false);
    if c.wireframe { s.display = Display::Wireframe; }
    if let Some(k) = c.section {
        let (lo, hi) = (bodies[0].1.min.map(f64::from), bodies[0].1.max.map(f64::from));
        let centre: V3 = std::array::from_fn(|i| apply(&bodies[0].2, [(lo[0] + hi[0]) / 2., (lo[1] + hi[1]) / 2., (lo[2] + hi[2]) / 2.])[i]);
        let normal = match k { 0 => [1., 0., 0.], 1 => [0., 1., 0.], 2 => [0., 0., 1.], _ => [1., 2., -0.5] };
        let mut cx = Cx::new(Box::new(|_, _| {}));
        s.change_section(&mut cx, Some(Section { point: centre, normal }));
        let deadline = std::time::Instant::now() + crate::GATE_WAIT;
        while s.sections.len() != s.shown.len() || s.sections.values().any(|cut| s.section != Some(cut.section)) {
            assert!(std::time::Instant::now() < deadline, "waiting for the section caps");
            s.receive_section(&mut cx);
            std::thread::yield_now();
        }
        if full {
            for cut in s.sections.values_mut() {
                cut.picking = picking::Tree::build((0..cut.triangles.len()).map(|_| HUGE));
            }
        }
    }
    s
}

fn points(s: &State, rng: &mut Rng, n: usize) -> Vec<Vec2d> {
    let mut out = Vec::new();
    for _ in 0..n / 2 {
        out.push(dvec2(s.rect.pos.x + rng.next() * s.rect.size.x, s.rect.pos.y + rng.next() * s.rect.size.y));
    }
    // Vertices, edge points, and just off them (silhouettes, shared vertices).
    for shown in &s.shown {
        let m = &shown.body.matrix;
        let mesh = &shown.body.mesh;
        for k in 0..n / 4 / s.shown.len() {
            let i = (rng.next() * mesh.positions.len() as f64) as usize % mesh.positions.len().max(1);
            if let Some([x, y]) = s.to_window(apply(m, mesh.positions[i].map(f64::from))) {
                let jitter = [0., 0.25, 1., 3., 6.][k % 5];
                out.push(dvec2(x + jitter * (rng.next() - 0.5), y + jitter * (rng.next() - 0.5)));
            }
            if mesh.edges.is_empty() { continue; }
            let e = (rng.next() * mesh.edges.len() as f64) as usize % mesh.edges.len();
            let t = rng.next();
            let [a, b] = mesh.edges[e].map(|p| p.map(f64::from));
            let p = std::array::from_fn(|i| a[i] + t * (b[i] - a[i]));
            if let Some([x, y]) = s.to_window(apply(m, p)) {
                let jitter = [0., 0.5, 2., 5.5, 6.5][k % 5];
                out.push(dvec2(x + jitter * (rng.next() - 0.5), y + jitter * (rng.next() - 0.5)));
            }
        }
    }
    out
}

/// An independent nearest-front-face scan, written without the view's helpers.
fn my_scan(s: &State, at: Vec2d) -> Option<(u64, Option<usize>)> {
    let (o, d) = s.ray_at(at);
    let forward = dot(d, s.camera.basis().2);
    let mut best: Option<(f64, u64, Option<usize>)> = None;
    for shown in &s.shown {
        let m = &shown.body.matrix;
        let (lo, ld) = (to_local_point(m, o), to_local_dir(m, d));
        let mesh = &shown.body.mesh;
        if std::env::var_os("PROBE_G_BODY_BOX").is_some()
            && crate::math::ray_box(lo, ld, mesh.min.map(f64::from), mesh.max.map(f64::from)).is_none() { continue; }
        let cut = s.sections.get(&shown.body.id);
        for (i, tri) in mesh.indices.chunks_exact(3).enumerate() {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(|k| mesh.positions[k as usize].map(f64::from));
            let Some(t) = crate::math::ray_triangle_sided(lo, ld, a, b, c, false) else { continue };
            if !s.camera.draws_depth(t * forward) { continue; }
            if cut.is_some_and(|cut| !cut.plane.keeps_hit([a, b, c], add(lo, scale(ld, t)))) { continue; }
            if best.is_none_or(|(far, ..)| t < far) { best = Some((t, shown.body.id, Some(i))); }
        }
        if let Some(cut) = cut {
            for &[a, b, c] in &cut.triangles {
                let Some(t) = crate::math::ray_triangle_sided(lo, ld, a, b, c, false) else { continue };
                if s.camera.draws_depth(t * forward) && best.is_none_or(|(far, ..)| t < far) {
                    best = Some((t, shown.body.id, None));
                }
            }
        }
    }
    best.map(|(_, id, tri)| (id, tri))
}

fn run(name: &str, bodies: Vec<(u64, Arc<MeshData>, M34)>, configs: &[Config], per: usize) -> (usize, usize, Vec<String>) {
    let mut rng = Rng(0x5eed ^ name.len() as u64);
    let (mut compared, mut independent) = (0, 0);
    let mut diffs = Vec::new();
    for &c in configs {
        let mut shown = bodies.clone();
        if c.moved { shown[0].2 = rot(33., [17., -4., 9.]); }
        if !c.second { shown.truncate(1); }
        let a = make(&shown, c, false);
        let b = make(&shown, c, true);
        for at in points(&a, &mut rng, per) {
            compared += 1;
            let (ta, tb) = (a.pointer_target(at), b.pointer_target(at));
            if ta != tb { diffs.push(format!("{name} {c:?} at {at:?}: pointer_target {ta:?} vs scan {tb:?}")); }
            let (oa, ob) = (a.other_parts(at), b.other_parts(at));
            if oa != ob {
                diffs.push(format!("{name} {c:?} at {at:?}: Select Other {:?} vs scan {:?}",
                    oa.iter().map(|h| (h.body, h.part)).collect::<Vec<_>>(), ob.iter().map(|h| (h.body, h.part)).collect::<Vec<_>>()));
            }
            let (o, d) = a.ray_at(at);
            let mine = my_scan(&a, at);
            let theirs = a.surface(o, d).map(|h| (h.body.id, h.triangle));
            independent += 1;
            if mine != theirs { diffs.push(format!("{name} {c:?} at {at:?}: surface {theirs:?} vs my scan {mine:?}")); }
        }
    }
    (compared, independent, diffs)
}

fn configs(section_ok: bool) -> Vec<Config> {
    let base = Config { view: 3, perspective: false, wireframe: false, section: None, moved: false, second: false, orbit: (0., 0.) };
    let mut v = vec![
        base,
        Config { view: 0, ..base },
        Config { view: 1, ..base },
        Config { orbit: (23., -17.), perspective: true, ..base },
        Config { wireframe: true, ..base },
        Config { wireframe: true, orbit: (-40., 12.), ..base },
        Config { moved: true, second: true, ..base },
        Config { moved: true, second: true, perspective: true, orbit: (75., 30.), ..base },
    ];
    if section_ok {
        v.extend([
            Config { section: Some(0), ..base },
            Config { section: Some(2), orbit: (10., 50.), ..base },
            Config { section: Some(3), moved: true, second: true, ..base },
            Config { section: Some(1), wireframe: true, ..base },
        ]);
    }
    v
}

#[test]
#[ignore]
fn probe_g_indexed_pick_matches_a_plain_scan() {
    let cube = Arc::new(super::cube());
    let grid = Arc::new(cube_grid(9, 7));
    let mut report = Vec::new();
    let mut total = (0, 0);
    let mut all_diffs = Vec::new();
    let mut cases: Vec<(String, Vec<(u64, Arc<MeshData>, M34)>, usize)> = vec![
        ("cube".into(), vec![(1, cube.clone(), IDENTITY), (2, grid.clone(), rot(0., [0., 0., -60.]))], 600),
        ("grid".into(), vec![(1, grid.clone(), IDENTITY), (2, cube.clone(), rot(10., [30., 30., 30.]))], 600),
    ];
    for part in ["enclosure-17", "flange-15", "bracket-7", "knob-2", "plate-5", "handle-and-funnel-3"] {
        let mesh = Arc::new(load(&format!("{part}.mesh")));
        cases.push((part.into(), vec![(1, mesh, IDENTITY), (2, cube.clone(), rot(0., [5., 5., 5.]))], 500));
    }
    for (name, bodies, per) in cases {
        let (n, m, diffs) = run(&name, bodies, &configs(true), per);
        report.push(format!("{name}: {n} pointer positions, {m} independent, {} differences", diffs.len()));
        total.0 += n; total.1 += m;
        all_diffs.extend(diffs);
    }
    for line in &report { eprintln!("{line}"); }
    let index: Vec<_> = all_diffs.iter().filter(|d| !d.contains("my scan")).collect();
    let mine: Vec<_> = all_diffs.iter().filter(|d| d.contains("my scan")).collect();
    eprintln!("index vs full scan: {}; view vs my independent scan: {}", index.len(), mine.len());
    for d in index.iter().take(30) { eprintln!("DIFF {d}"); }
    for d in mine.iter().take(5) { eprintln!("MINE {d}"); }
    eprintln!("total {total:?}, differences {}", all_diffs.len());
    assert!(all_diffs.is_empty());
}

#[test]
#[ignore]
fn probe_g_indexed_pick_matches_a_plain_scan_large() {
    let grid = Arc::new(load("pattern-grid-5.mesh"));
    let cube = Arc::new(super::cube());
    let cfgs = [
        Config { view: 3, perspective: false, wireframe: false, section: None, moved: false, second: false, orbit: (0., 0.) },
        Config { view: 3, perspective: true, wireframe: true, section: None, moved: true, second: true, orbit: (20., 20.) },
        Config { view: 0, perspective: false, wireframe: false, section: Some(0), moved: false, second: false, orbit: (15., -10.) },
    ];
    let (n, m, diffs) = run("pattern-grid", vec![(1, grid, IDENTITY), (2, cube, IDENTITY)], &cfgs, 200);
    for d in diffs.iter().take(40) { eprintln!("DIFF {d}"); }
    eprintln!("pattern-grid: {n} positions, {m} independent, {} differences", diffs.len());
    assert!(diffs.is_empty());
}
