//! A cut that goes through ends clear of the part (through1). A Through All whose tool reached
//! 1e-6 of the part's size past it ended its walls 2e-5 mm past a 20 mm part: the kernel took
//! the tool's floor for the part's far face and kept the walls down to the floor, and the window
//! wrote 23119.999 for 23120 (by-hand session 10). The class is held by a table generated from
//! its lists: the part's size by the part by the cut's outline by the face it is cut from by the
//! end, each a real document made through the document's commands (a sketch on the face, Extrude
//! Cut, the end set as the window sets it; a Hole on a flat or a round face). Each cell asserts,
//! on the display worker's final answer: exact; the volume the hand figure within the bound the
//! body states; the body's exact box the part's (nothing reaches past it); the faces inside the
//! part (the cut's walls, a pocket's) their hand area within the area's bound; and the body's
//! whole area its hand area. A cell the kernel does not build exact is held to the bound its body
//! states and to the part's box, an Up to Next the program refuses to its words, and both counted.
//!
//! `SOLID_THROUGH_CELLS=all` prints every cell; the failing ones are always printed, counted by
//! size and by end, before the assertion.
use solid_engine::{
    CylinderHolePick, DisplayWorker, Engine, FacePick, Job, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, P3,
};
use solid_model::{CombineMode, Document, ExtrusionEnd, ItemId, Shape, ShapeKind};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

const SIZES: [f64; 11] = [0.5, 1., 2., 5., 10., 15., 20., 25., 50., 200., 5000.];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    /// A box about the origin, half sizes (S, S/2, 3S/4).
    Centred,
    /// A box wholly away from the origin: x from S/2 to S, its other sides as far out.
    Away,
    /// A cylinder of radius S and height S, a circle sketched on Top and extruded.
    Cylinder,
    /// The centred box with a pocket already cut into the face the cut leaves by.
    Pocketed,
}
const PARTS: [Part; 4] = [Part::Centred, Part::Away, Part::Cylinder, Part::Pocketed];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape2 {
    /// A slot 0.05 of the face long one way and 0.733 the other (the designer's 2 x 22 on 40 x 30).
    Slot,
    /// A rectangle inside the face, 0.3 of it each way.
    Rect,
    /// A circle of 0.15 of the face's smaller side.
    Circle,
}
const OUTLINES: [Shape2; 3] = [Shape2::Slot, Shape2::Rect, Shape2::Circle];

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Eq, Ord)]
enum End {
    ThroughAll,
    ThroughAllBoth,
    /// Blind, its depth exactly the distance to the face it leaves by.
    BlindToFar,
    /// Up to Next, where the next face is the one it leaves by.
    UpToNext,
    /// A Hole Through All, from a flat face (the outline's circle only).
    HoleFlat,
    /// A Hole Through All across the cylinder, from its round face.
    HoleRound,
}
const CUT_ENDS: [End; 4] = [End::ThroughAll, End::ThroughAllBoth, End::BlindToFar, End::UpToNext];

/// The six directions a cut can come from: the outward normal of the face it starts on.
const FACES: [P3; 6] = [[0., 1., 0.], [0., -1., 0.], [1., 0., 0.], [-1., 0., 0.], [0., 0., 1.], [0., 0., -1.]];

#[derive(Clone, Copy, Debug)]
struct Cell {
    size: f64,
    part: Part,
    outline: Shape2,
    face: P3,
    end: End,
}

fn cells() -> Vec<Cell> {
    let mut out = Vec::new();
    for size in SIZES {
        for part in PARTS {
            let faces: &[P3] = if part == Part::Cylinder { &FACES[..2] } else { &FACES };
            for &face in faces {
                for outline in OUTLINES {
                    for end in CUT_ENDS {
                        out.push(Cell { size, part, outline, face, end });
                    }
                }
                out.push(Cell { size, part, outline: Shape2::Circle, face, end: End::HoleFlat });
            }
            if part == Part::Cylinder {
                out.push(Cell { size, part, outline: Shape2::Circle, face: [1., 0., 0.], end: End::HoleRound });
            }
        }
    }
    out
}

fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// The part's box: its middle and full sizes. A cylinder's is its own box.
fn part_box(c: &Cell) -> (P3, P3) {
    let s = c.size;
    match c.part {
        Part::Centred | Part::Pocketed => ([0.; 3], [2. * s, s, 1.5 * s]),
        Part::Away => ([0.75 * s, 0.75 * s, 0.75 * s], [0.5 * s, 0.25 * s, 0.375 * s]),
        Part::Cylinder => ([0., 0.5 * s, 0.], [2. * s, s, 2. * s]),
    }
}

/// The first build's display worker answer, final, for one body.
fn final_build(worker: &DisplayWorker, events: &mpsc::Receiver<()>, revision: &mut u64, doc: &Document, id: ItemId)
    -> Result<Arc<Mesh>, String>
{
    *revision += 1;
    worker.submit(Job { revision: *revision, bodies: vec![(id, doc.tagged_solid_of(id).ok_or("no solid")?)] });
    let hang = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
    let mut deadline = Instant::now() + hang;
    loop {
        while let Some((mut built, finished)) = worker.poll() {
            if finished && built.revision == *revision {
                return built.bodies.pop().ok_or("no body")?.1.map_err(|e| e.message);
            }
            deadline = Instant::now() + hang;
        }
        if events.recv_timeout(deadline.saturating_duration_since(Instant::now())).is_err() {
            panic!("waited {} s for the final build of {id}", hang.as_secs());
        }
    }
}

/// One side's outline in the face's sketch: its outline, area and perimeter, for a face whose
/// extents along the sketch's two axes are `eu` and `ev`, centred at `at`.
fn outline(kind: Shape2, at: [f64; 2], eu: f64, ev: f64) -> (Outline, f64, f64) {
    match kind {
        Shape2::Slot => {
            let size = [0.05 * eu, 0.733 * ev];
            (Outline::Rect { center: at, size }, size[0] * size[1], 2. * (size[0] + size[1]))
        }
        Shape2::Rect => {
            let size = [0.3 * eu, 0.3 * ev];
            (Outline::Rect { center: at, size }, size[0] * size[1], 2. * (size[0] + size[1]))
        }
        Shape2::Circle => {
            let r = 0.15 * eu.min(ev);
            (Outline::Circle { center: at, radius: r }, PI * r * r, 2. * PI * r)
        }
    }
}

/// The complete elliptic integrals K(k) and E(k), by the arithmetic-geometric mean.
fn elliptic(k: f64) -> (f64, f64) {
    let (mut a, mut b) = (1., (1. - k * k).sqrt());
    let mut sum = k * k / 2.;
    let mut power = 1.;
    for _ in 0..40 {
        let next = ((a + b) / 2., (a * b).sqrt());
        let c = (a - b) / 2.;
        power *= 2.;
        sum += power * c * c / 2.;
        (a, b) = next;
    }
    let kk = PI / (2. * a);
    (kk, kk * (1. - sum))
}

/// What a cell's part is made of and what the hand says of it after the cut.
struct Hand {
    volume: f64,
    area: f64,
    /// The area of the faces that lie inside the part's outer surface (walls, floors).
    inner: f64,
}

struct Built {
    doc: Document,
    id: ItemId,
    hand: Hand,
    /// The part's own box, low and high corners.
    bounds: [P3; 2],
}

fn engine_build(doc: &Document, id: ItemId) -> Result<Arc<Mesh>, String> {
    let mesh = MeshEngine::new().build(&doc.tagged_solid_of(id).ok_or("no solid")?).map_err(|e| e.message)?;
    if !mesh.exact {
        return Err(format!("the stock is not exact: {:?}", mesh.approximation_reason()));
    }
    Ok(mesh)
}

/// A sketch on the flat face of `stock` facing `normal` through `point`, with `kind` centred on
/// the face's middle `centre`: the sketch, the outline's area and perimeter.
fn face_sketch(doc: &mut Document, stock: ItemId, point: P3, normal: P3, centre: P3, extents: P3, kind: Shape2)
    -> Result<(ItemId, f64, f64), String>
{
    let mesh = engine_build(doc, stock)?;
    let face = mesh.face_at(point, normal).ok_or("no face there")?;
    let (name, grid, plane) = mesh.sketch_support(face as usize).ok_or("the face gives no support")?;
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).map_err(|e| e.message)?;
    let (x, y, _) = frame.axes();
    let along = |axis: P3| (0..3).map(|i| axis[i].abs() * extents[i]).sum::<f64>();
    let local = [dot(sub(centre, frame.position), x), dot(sub(centre, frame.position), y)];
    let sketch = doc.add_sketch(plane);
    doc.attach_sketch(sketch, stock, name, grid, plane, (frame.position, frame.rotation))?;
    let (o, area, perimeter) = outline(kind, local, along(x), along(y));
    doc.try_sketch_add(sketch, o).map_err(|e| format!("{e:?}"))?;
    Ok((sketch, area, perimeter))
}

fn build_cell(c: &Cell) -> Result<Built, String> {
    let mut doc = Document::new();
    let s = c.size;
    let (_, full) = part_box(c);
    // The part, made as a person makes it.
    let (mut stock, mut volume, mut area) = match c.part {
        Part::Cylinder => {
            let sketch = doc.add_sketch(Plane::Xz);
            doc.try_sketch_add(sketch, Outline::Circle { center: [0., 0.], radius: s }).map_err(|e| format!("{e:?}"))?;
            let id = doc.extrude(sketch, s).ok_or("no Extrude")?;
            (id, PI * s * s * s, 2. * PI * s * s + 2. * PI * s * s)
        }
        Part::Away => {
            // A rectangle sketched on a plane parallel to Top at y = 5/8 S, extruded S/4.
            let sketch = doc.add_sketch_placed(Plane::Xz, [0., 0.625 * s, 0.], [0.; 3]).ok_or("no sketch")?;
            doc.try_sketch_add(sketch, Outline::Rect { center: [0.75 * s, 0.75 * s], size: [full[0], full[2]] })
                .map_err(|e| format!("{e:?}"))?;
            let id = doc.extrude(sketch, full[1]).ok_or("no Extrude")?;
            (id, full[0] * full[1] * full[2], 2. * (full[0] * full[1] + full[1] * full[2] + full[0] * full[2]))
        }
        _ => {
            let id = doc.add(ShapeKind::Box);
            doc.set_shape(id, Shape::Box { width: full[0], height: full[1], depth: full[2] });
            // About the origin: a new box stands on the ground, and the cut places it so.
            doc.set_position(id, [0.; 3]);
            (id, full[0] * full[1] * full[2], 2. * (full[0] * full[1] + full[1] * full[2] + full[0] * full[2]))
        }
    };
    let built = engine_build(&doc, stock)?;
    let bounds = built.exact_bounds.ok_or("no exact box")?;
    for i in 0..3 {
        let side = bounds[1][i] - bounds[0][i];
        if (side - full[i]).abs() > 1e-9 * s {
            return Err(format!("the part is not the size the table gave it: {bounds:?}"));
        }
        if c.part == Part::Away && bounds[0][i] * bounds[1][i] <= 0. {
            return Err(format!("the part is not wholly away from the origin: {bounds:?}"));
        }
    }
    let middle: P3 = std::array::from_fn(|i| (bounds[0][i] + bounds[1][i]) / 2.);
    let half = full.map(|v| v / 2.);
    let n = c.face;
    let axis = (0..3).find(|&i| n[i] != 0.).unwrap();
    // How far the cut goes through the part, and the face it starts on (middle).
    let thickness = full[axis];
    let entry: P3 = std::array::from_fn(|i| if i == axis { middle[i] + n[i] * half[i] } else { middle[i] });
    let exit: P3 = std::array::from_fn(|i| if i == axis { middle[i] - n[i] * half[i] } else { middle[i] });
    let mut inner = 0.;
    let mut through = thickness;
    if c.part == Part::Pocketed {
        // A pocket into the exit face, 0.6 by 0.9 of it and 0.2 of the thickness deep.
        let depth = 0.2 * thickness;
        let back = n.map(|v| -v);
        let mesh = engine_build(&doc, stock)?;
        let face = mesh.face_at(exit, back).ok_or("no exit face")?;
        let (name, grid, plane) = mesh.sketch_support(face as usize).ok_or("no support")?;
        let frame = mesh.resolve_sketch_plane(&name, &grid, plane).map_err(|e| e.message)?;
        let (x, y, _) = frame.axes();
        let along = |a: P3| (0..3).map(|i| a[i].abs() * full[i]).sum::<f64>();
        let local = [dot(sub(exit, frame.position), x), dot(sub(exit, frame.position), y)];
        let size = [0.6 * along(x), 0.9 * along(y)];
        let sketch = doc.add_sketch(plane);
        doc.attach_sketch(sketch, stock, name, grid, plane, (frame.position, frame.rotation))?;
        doc.try_sketch_add(sketch, Outline::Rect { center: local, size }).map_err(|e| format!("{e:?}"))?;
        let (pocket, _) = doc.extrude_on_body(CombineMode::Cut, stock, sketch, -depth)?;
        stock = pocket;
        volume -= size[0] * size[1] * depth;
        area += 2. * (size[0] + size[1]) * depth;
        inner += 2. * (size[0] + size[1]) * depth + size[0] * size[1];
        through -= depth;
    }
    let extents = full;
    let id = match c.end {
        End::HoleFlat => {
            let (eu, ev) = {
                let others: Vec<f64> = (0..3).filter(|&i| i != axis).map(|i| extents[i]).collect();
                (others[0], others[1])
            };
            let r = 0.15 * eu.min(ev);
            let hole = doc.hole(stock, 2. * r, None, FacePick { point: entry, normal: n }).ok_or("no Hole")?;
            volume -= PI * r * r * through;
            area += 2. * PI * r * through - 2. * PI * r * r;
            inner += 2. * PI * r * through - if c.part == Part::Pocketed { PI * r * r } else { 0. };
            hole
        }
        End::HoleRound => {
            // Across the cylinder at half its height, from its round face, Through All.
            let r = 0.15 * s;
            let mesh = engine_build(&doc, stock)?;
            let at = [s, 0.5 * s, 0.];
            let face = mesh.face_at(at, [1., 0., 0.]).ok_or("no round face")?;
            let pick: CylinderHolePick = mesh
                .cylinder_hole_pick(MeshHit { part: MeshPart::Face(face), point: at, normal: [1., 0., 0.] })
                .map_err(|e| e.message)?
                .ok_or("not a round face")?;
            let hole = doc.hole_on_cylinder(stock, pick, 2. * r).ok_or("no Hole on the cylinder")?;
            let (k, e) = elliptic(r / s);
            // The integral of sqrt(S^2 - z^2) over the drill's disc, twice: both sides of the axis.
            let half_steinmetz = 4. * s / 3. * ((s * s + r * r) * e - (s * s - r * r) * k);
            volume -= 2. * half_steinmetz;
            // The bore's wall: r times the chord through the cylinder, round the drill.
            let wall = 8. * r * s * e;
            // The two openings in the round face are what the drill's chords leave of it.
            let openings = 2. * 4. * s * s * (e_opening(r / s));
            area += wall - openings;
            inner += wall;
            hole
        }
        _ => {
            let (sketch, a, perimeter) = face_sketch(&mut doc, stock, entry, n, entry, extents, c.outline)?;
            let (cut, tool) = doc.extrude_on_body(CombineMode::Cut, stock, sketch, -0.5 * through)?;
            match c.end {
                End::ThroughAll => doc.set_extrusion_end(cut, ExtrusionEnd::ThroughAll, None)?,
                End::ThroughAllBoth => {
                    if !doc.set_extrude(tool, -0.5 * through, true) {
                        return Err("Both sides refused".into());
                    }
                    doc.set_extrusion_end(cut, ExtrusionEnd::ThroughAll, None)?;
                }
                End::BlindToFar => doc.set_extrusion_depth(cut, through)?,
                End::UpToNext => doc.set_extrusion_end(cut, ExtrusionEnd::UpToNext, None)?,
                _ => unreachable!(),
            }
            volume -= a * through;
            area += perimeter * through - 2. * a;
            inner += perimeter * through - if c.part == Part::Pocketed { a } else { 0. };
            cut
        }
    };
    Ok(Built { doc, id, hand: Hand { volume, area, inner }, bounds })
}

/// The area of one opening a drill of radius `r` makes in a cylinder of radius `s`, over 4 s^2,
/// as a function of k = r / s: the opening is the drill's disc projected onto the cylinder,
/// whose area is the integral over the disc of s / sqrt(s^2 - z^2) (z across the axis).
fn e_opening(k: f64) -> f64 {
    // In units of s: the integral over the unit... done numerically, with z = k sin(t).
    let n = 20000;
    let mut sum = 0.;
    for i in 0..=n {
        let t = -PI / 2. + PI * i as f64 / n as f64;
        let w = if i == 0 || i == n { 1. } else if i % 2 == 1 { 4. } else { 2. };
        let z = k * t.sin();
        // The disc's width at z is 2 sqrt(k^2 - z^2) = 2 k cos t; dz = k cos t dt.
        sum += w * (2. * k * t.cos()) / (1. - z * z).sqrt() * k * t.cos();
    }
    sum * (PI / n as f64) / 3. / 4.
}

/// Whether a face lies on the part's outer surface: a flat face on a side of the part's box (a
/// flat face's middle lies on it exactly), the cylinder's own round face by its diameter.
fn on_outside(c: &Cell, mesh: &Mesh, bounds: &[P3; 2], face: usize) -> bool {
    let f = &mesh.face_info[face];
    if f.normal.is_none() {
        return c.part == Part::Cylinder && mesh.round_face(face).is_some_and(|r| (r.diameter - 2. * c.size).abs() < 1e-9 * c.size);
    }
    let eps = 1e-9 * c.size;
    (0..3).any(|i| (f.middle[i] - bounds[0][i]).abs() < eps || (f.middle[i] - bounds[1][i]).abs() < eps)
}

/// The mark of a cell whose body the kernel does not build exact: it is held to the bound the
/// body states for its volume and to the part's box, and counted.
const APPROXIMATE: &str = "approximate: ";
/// The mark of an Up to Next cut the program refuses in words: counted.
const REFUSED: &str = "refused: ";
/// The words of a refused Up to Next.
const REFUSED_WORDS: &str = "The exact build could not verify the Up to Next cut.";

/// What is wrong with one cell, or None.
fn check(c: &Cell, worker: &DisplayWorker, events: &mpsc::Receiver<()>, revision: &mut u64) -> Option<String> {
    let built = match build_cell(c) {
        Ok(b) => b,
        Err(e) => return Some(format!("not made: {e}")),
    };
    let mesh = match final_build(worker, events, revision, &built.doc, built.id) {
        Ok(m) => m,
        Err(e) if c.end == End::UpToNext && e.contains("could not verify") => {
            return Some(if e.contains(REFUSED_WORDS) { format!("{REFUSED}{e}") } else { format!("refused in other words: {e}") });
        }
        Err(e) => return Some(format!("failed: {e}")),
    };
    if !mesh.exact {
        // Held to what it states: the volume within the body's own bound of the hand figure, and
        // its triangles inside the part's box as the drawing stores it (in f32, rounded alike).
        let volume = mesh.shown_volume(built.doc.sketch_miss(built.id));
        let mut wrong = Vec::new();
        if (volume.value - built.hand.volume).abs() > volume.error {
            wrong.push(format!("approximate volume {:.9} for {:.9} (its bound {:.3e})", volume.value, built.hand.volume, volume.error));
        }
        let axes: &[usize] = if c.part == Part::Cylinder { &[1] } else { &[0, 1, 2] };
        for &i in axes {
            if mesh.min[i] < built.bounds[0][i] as f32 || mesh.max[i] > built.bounds[1][i] as f32 {
                wrong.push(format!("the approximate body reaches past the part: {:?} {:?}", mesh.min, mesh.max));
                break;
            }
        }
        return Some(if wrong.is_empty() {
            format!("{APPROXIMATE}{:?}, volume {:.9} for {:.9} (bound {:.3e})", mesh.approximation_reason(), volume.value, built.hand.volume, volume.error)
        } else {
            wrong.join("; ")
        });
    }
    let miss = built.doc.sketch_miss(built.id);
    let volume = mesh.shown_volume(miss);
    let area = mesh.shown_area(miss);
    let mut wrong = Vec::new();
    if (volume.value - built.hand.volume).abs() > volume.error {
        wrong.push(format!("volume {:.12} for {:.12} (bound {:.3e})", volume.value, built.hand.volume, volume.error));
    }
    if (area.value - built.hand.area).abs() > area.error {
        wrong.push(format!("area {:.9} for {:.9} (bound {:.3e})", area.value, built.hand.area, area.error));
    }
    let inner: f64 = (0..mesh.face_info.len()).filter(|&i| !on_outside(c, &mesh, &built.bounds, i)).map(|i| mesh.face_info[i].area.abs()).sum();
    if (inner - built.hand.inner).abs() > area.error {
        wrong.push(format!("walls {:.9} for {:.9} (bound {:.3e})", inner, built.hand.inner, area.error));
    }
    match mesh.exact_bounds {
        Some([lo, hi]) => {
            // The part's box to the rounding of its coordinates: 2e-5 past a 20 mm part shows.
            let eps = 64. * f64::EPSILON * c.size.max(1.);
            // A cylinder's box across its axis is the kernel's box of a round face, looser than its
            // rounding; along its axis (where its cuts from a cap run) it is its caps'. The walls
            // of a Hole across it are held by their area.
            let axes: &[usize] = if c.part == Part::Cylinder { &[1] } else { &[0, 1, 2] };
            let past = axes.iter().map(|&i| (built.bounds[0][i] - lo[i]).max(hi[i] - built.bounds[1][i])).fold(0., f64::max);
            if past > eps {
                wrong.push(format!("the body reaches {past:.3e} mm past the part"));
            }
        }
        None => wrong.push("no exact box".into()),
    }
    (!wrong.is_empty()).then(|| wrong.join("; "))
}

fn name(c: &Cell) -> String {
    format!("size {} | {:?} | {:?} | from {:?} | {:?}", c.size, c.part, c.outline, c.face, c.end)
}

#[test]
fn a_cut_that_goes_through_ends_clear_of_the_part_at_every_size_part_outline_face_and_end() {
    let all = cells();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get() / 4).clamp(1, 4);
    let results: Vec<(usize, Option<String>)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads).map(|_| scope.spawn(|| {
            let (wake, events) = mpsc::channel();
            let worker = DisplayWorker::new(move || {
                let _ = wake.send(());
            });
            let mut revision = 0;
            let mut out = Vec::new();
            loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(c) = all.get(i) else { break };
                out.push((i, check(c, &worker, &events, &mut revision)));
            }
            out
        })).collect();
        handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let mut results = results;
    results.sort_by_key(|r| r.0);
    let every = std::env::var("SOLID_THROUGH_CELLS").is_ok_and(|v| v == "all");
    let mut by_size: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_end: BTreeMap<End, usize> = BTreeMap::new();
    let mut failing = 0;
    let (mut approximate, mut refused) = (Vec::new(), Vec::new());
    for (i, wrong) in &results {
        let c = &all[*i];
        match wrong {
            Some(w) if w.starts_with(APPROXIMATE) => {
                println!("APPROX {}: {}", name(c), &w[APPROXIMATE.len()..]);
                approximate.push(*c);
            }
            Some(w) if w.starts_with(REFUSED) => {
                println!("REFUSED {}: {}", name(c), &w[REFUSED.len()..]);
                refused.push(*c);
            }
            Some(w) => {
                failing += 1;
                *by_size.entry(format!("{:>6}", c.size)).or_default() += 1;
                *by_end.entry(c.end).or_default() += 1;
                println!("FAIL {}: {w}", name(c));
            }
            None if every => println!("ok   {}", name(c)),
            None => {}
        }
    }
    println!(
        "through ends: {} cells, {failing} failing, {} approximate within their bounds, {} refused in words",
        all.len(), approximate.len(), refused.len()
    );
    println!("failing by size: {by_size:?}");
    println!("failing by end: {by_end:?}");
    assert_eq!(failing, 0, "{failing} of {} cells failed (listed above)", all.len());
    // Approximate: parts of 2 mm and less, whose slots and circles are hundredths of a millimetre,
    // and the Hole across the cylinder at 0.5 and 5000 mm. Refused: Up to Next at 0.5 to 2 mm.
    // A cell that moves between the lists, or into either, changes a count.
    assert_eq!((approximate.len(), refused.len()), (APPROXIMATE_CELLS, REFUSED_CELLS), "approximate and refused cells");
}

/// The cells the kernel does not build exact, each within its own bound (at this repair).
const APPROXIMATE_CELLS: usize = 168;
/// The Up to Next cells the program refuses in words (at this repair).
const REFUSED_CELLS: usize = 48;

/// The designer's part (by-hand session 10) and the cylinder of the triage, as saved files.
#[test]
fn the_designers_box_and_the_cylinder_read_their_hand_figures() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/through_ends");
    let (wake, events) = mpsc::channel();
    let worker = DisplayWorker::new(move || {
        let _ = wake.send(());
    });
    let mut revision = 0;
    for (file, id, hand, shown) in [
        ("box-throughall-23119.999.solid", 4, 23120., 23120.),
        ("cylinder-slot-through-all.solid", 5, PI * 225. * 20. - 880., 13257.167),
    ] {
        let doc = Document::open(&root.join(file)).unwrap();
        let mesh = final_build(&worker, &events, &mut revision, &doc, id).unwrap();
        assert!(mesh.exact, "{file}");
        let volume = mesh.shown_volume(doc.sketch_miss(id));
        assert!((volume.value - hand).abs() <= volume.error, "{file}: {:.12} for {hand:.12}", volume.value);
        let written = (volume.shown() * 1000.).round() / 1000.;
        assert_eq!(written, shown, "{file}");
        let [lo, _] = mesh.exact_bounds.unwrap();
        assert!(lo[1] >= 0., "{file}: the body reaches {} below the part", -lo[1]);
    }
}
