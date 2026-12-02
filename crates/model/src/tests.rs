use crate::*;
use solid_engine::{Engine, MeshEngine, Solid};
use std::f64::consts::PI;
use std::path::PathBuf;

const KINDS: [ShapeKind; 5] = [ShapeKind::Box, ShapeKind::Cylinder, ShapeKind::Cone, ShapeKind::Sphere, ShapeKind::Torus];

/// A fresh folder for one test's files, removed when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new(test: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("solid-model-{}-{test}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Folder(path)
    }

    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    fn files(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&self.0).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        names
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn inferred_save_destination_cannot_replace_a_file_created_after_preparation() {
    let folder = Folder::new("inferred-name");
    let path = folder.file("part.solid");
    let mut doc = Document::new();
    doc.add(ShapeKind::Box);
    let save = doc.prepare_save(&path).unwrap();
    std::fs::write(&path, b"other document").unwrap();
    assert!(save.write_with_mode(WriteMode::CreateNew).unwrap_err().contains("already exists"));
    assert_eq!(std::fs::read(&path).unwrap(), b"other document");
    assert_eq!(folder.files(), ["part.solid"]);
}

fn names(doc: &Document) -> Vec<&str> {
    doc.items().iter().map(|item| item.name.as_str()).collect()
}

/// A document with one of each kind, edited so that no field is at its default.
fn busy_document() -> Document {
    let mut doc = Document::new();
    let ids: Vec<ItemId> = KINDS.iter().map(|kind| doc.add(*kind)).collect();
    doc.rename(ids[0], "Base \"plate\" \\ 1\n\ttab, é and 日本");
    doc.set_shape(ids[0], Shape::Box { width: 0.1, height: 1e-7, depth: 123456.789 });
    doc.set_position(ids[1], [-0.0, 1e300, -1e-300]);
    doc.set_rotation(ids[1], [0.1 + 0.2, -359.99999999999994, 1.0 / 3.0]);
    doc.set_shape(ids[2], Shape::Cone { radius: 2.5, top_radius: 7.25, height: f64::MAX });
    doc.set_position(ids[2], [f64::MIN_POSITIVE, 5e-324, -f64::MAX]);
    doc.set_color(ids[3], [0, 255, 7]);
    doc.set_visible(ids[4], false);
    doc.set_shape(ids[4], Shape::Torus { radius: 1e16, tube: 1e15 + 1.0 });
    doc.rename(ids[3], "");
    doc
}

#[test]
fn shapes_describe_themselves() {
    assert_eq!(KINDS.map(|kind| Shape::default_of(kind).kind_name()), ["Box", "Cylinder", "Cone", "Sphere", "Torus"]);
    for kind in KINDS {
        let shape = Shape::default_of(kind);
        assert_eq!(shape.kind(), kind);
        let across = 2.0 * shape.half_extents().into_iter().fold(0.0, f64::max);
        assert!((20.0..=60.0).contains(&across), "a default {kind:?} is {across} mm across");
    }
    assert_eq!(Shape::Box { width: 40.0, height: 20.0, depth: 30.0 }.params(), [("Width", 40.0), ("Height", 20.0), ("Depth", 30.0)]);
    assert_eq!(Shape::Cylinder { radius: 15.0, height: 40.0 }.params(), [("Radius", 15.0), ("Height", 40.0)]);
    assert_eq!(Shape::Cone { radius: 15.0, top_radius: 3.0, height: 40.0 }.params(), [("Radius", 15.0), ("Top radius", 3.0), ("Height", 40.0)]);
    assert_eq!(Shape::Sphere { radius: 20.0 }.params(), [("Radius", 20.0)]);
    assert_eq!(Shape::Torus { radius: 20.0, tube: 6.0 }.params(), [("Radius", 20.0), ("Tube radius", 6.0)]);
}

#[test]
fn shapes_report_their_exact_measures() {
    let cases = [
        (Shape::Box { width: 40.0, height: 20.0, depth: 30.0 }, 24000.0, 5200.0, [40.0, 20.0, 30.0]),
        (Shape::Cylinder { radius: 15.0, height: 40.0 }, 9000.0 * PI, 1650.0 * PI, [30.0, 40.0, 30.0]),
        (Shape::Cone { radius: 4.0, top_radius: 8.0, height: 3.0 }, 112.0 * PI, 140.0 * PI, [16.0, 3.0, 16.0]),
        (Shape::Sphere { radius: 6.0 }, 288.0 * PI, 144.0 * PI, [12.0; 3]),
        (Shape::Torus { radius: 20.0, tube: 6.0 }, 1440.0 * PI * PI, 480.0 * PI * PI, [52.0, 12.0, 52.0]),
    ];
    for (shape, volume, area, size) in cases {
        let actual_volume = shape.volume();
        let actual_area = shape.surface_area();
        assert!((actual_volume - volume).abs() < 1e-12 * volume, "{shape:?} volume: {actual_volume}, expected {volume}");
        assert!((actual_area - area).abs() < 1e-12 * area, "{shape:?} area: {actual_area}, expected {area}");
        assert_eq!(shape.size(), size, "{shape:?}");
    }
}

#[test]
fn a_frustum_can_be_a_cylinder_or_a_pointed_cone() {
    let cylinder = Shape::Cylinder { radius: 3.0, height: 4.0 };
    let equal_radii = Shape::Cone { radius: 3.0, top_radius: 3.0, height: 4.0 };
    assert!((equal_radii.volume() - cylinder.volume()).abs() < 1e-12);
    assert!((equal_radii.surface_area() - cylinder.surface_area()).abs() < 1e-12);

    // A radius of 3 and a height of 4 give a slant of 5.
    let pointed = Shape::Cone { radius: 3.0, top_radius: 0.0, height: 4.0 };
    assert!((pointed.volume() - 12.0 * PI).abs() < 1e-12);
    assert!((pointed.surface_area() - 24.0 * PI).abs() < 1e-12);
}

#[test]
fn mesh_volumes_are_within_one_percent_of_exact_volumes() {
    let mut engine = MeshEngine::mesh_only();
    let frustum = Shape::Cone { radius: 4.0, top_radius: 8.0, height: 3.0 };
    for shape in KINDS.map(Shape::default_of).into_iter().chain([frustum]) {
        let mesh = engine.build(&shape.to_solid()).unwrap_or_else(|error| panic!("{shape:?} did not build: {error}"));
        let exact = shape.volume();
        assert!((mesh.volume - exact).abs() <= 0.01 * exact, "{shape:?}: mesh volume {}, exact {exact}", mesh.volume);
        if shape.kind() != ShapeKind::Box {
            assert!(mesh.volume < exact, "{shape:?}: mesh volume {} should be smaller than {exact}", mesh.volume);
        }
    }
}

#[test]
fn with_param_sets_one_parameter() {
    let cuboid = Shape::Box { width: 40.0, height: 20.0, depth: 30.0 };
    assert_eq!(cuboid.with_param(0, 1.5), Some(Shape::Box { width: 1.5, height: 20.0, depth: 30.0 }));
    assert_eq!(cuboid.with_param(1, 1.5), Some(Shape::Box { width: 40.0, height: 1.5, depth: 30.0 }));
    assert_eq!(cuboid.with_param(2, 1.5), Some(Shape::Box { width: 40.0, height: 20.0, depth: 1.5 }));
    assert_eq!(cuboid.with_param(3, 1.5), None, "a box has three parameters");
    let cone = Shape::Cone { radius: 15.0, top_radius: 0.0, height: 40.0 };
    assert_eq!(cone.with_param(1, 4.0), Some(Shape::Cone { radius: 15.0, top_radius: 4.0, height: 40.0 }));
    assert_eq!(cone.with_param(1, 0.0), Some(cone.clone()), "a top radius of zero is a point");
    assert_eq!(cone.with_param(1, 30.0), Some(Shape::Cone { radius: 15.0, top_radius: 30.0, height: 40.0 }), "wider at the top is a solid too");
    // Setting each parameter to its own value changes nothing, and every index is covered.
    for kind in KINDS {
        let shape = Shape::default_of(kind);
        for (index, (_, value)) in shape.params().into_iter().enumerate() {
            assert_eq!(shape.with_param(index, value), Some(shape.clone()));
            let doubled = shape.with_param(index, value * 1.25 + 1.0).unwrap();
            assert_eq!(doubled.params()[index].1, value * 1.25 + 1.0);
            assert_eq!(doubled.params().len(), shape.params().len());
        }
        assert_eq!(shape.with_param(shape.params().len(), 1.0), None);
    }
}

#[test]
fn with_param_rejects_what_is_not_a_solid() {
    for kind in KINDS {
        let shape = Shape::default_of(kind);
        for (index, (label, _)) in shape.params().into_iter().enumerate() {
            for bad in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                assert_eq!(shape.with_param(index, bad), None, "{kind:?} {label} = {bad}");
            }
            if label != "Top radius" {
                assert_eq!(shape.with_param(index, 0.0), None, "{kind:?} {label} = 0");
            }
        }
    }
    let torus = Shape::Torus { radius: 20.0, tube: 6.0 };
    assert_eq!(torus.with_param(1, 20.0), None, "a tube as wide as the radius closes the hole");
    assert_eq!(torus.with_param(1, 25.0), None);
    assert_eq!(torus.with_param(0, 6.0), None, "a radius as small as the tube closes the hole");
    assert_eq!(torus.with_param(0, 3.0), None);
    assert!(torus.with_param(1, 19.9).is_some() && torus.with_param(0, 6.1).is_some());
    let cone = Shape::Cone { radius: 15.0, top_radius: 0.0, height: 40.0 };
    assert_eq!(cone.with_param(1, -0.5), None, "a cone's top radius cannot be negative");
}

#[test]
fn every_shape_builds_and_fills_its_half_extents() {
    let mut engine = MeshEngine::new();
    let mut shapes: Vec<Shape> = KINDS.iter().map(|kind| Shape::default_of(*kind)).collect();
    shapes.push(Shape::Cone { radius: 10.0, top_radius: 25.0, height: 5.0 });
    shapes.push(Shape::Cone { radius: 10.0, top_radius: 10.0, height: 5.0 });
    shapes.push(Shape::Torus { radius: 5.0, tube: 4.99 });
    shapes.push(Shape::Box { width: 0.001, height: 1000.0, depth: 3.0 });
    for shape in shapes {
        let mesh = engine.build(&shape.to_solid()).unwrap_or_else(|error| panic!("{shape:?} did not build: {error}"));
        assert!(mesh.volume > 0.0);
        let half = shape.half_extents();
        for axis in 0..3 {
            assert!((f64::from(mesh.max[axis]) - half[axis]).abs() < 1e-4 * half[axis].max(1.0) && (f64::from(mesh.min[axis]) + half[axis]).abs() < 1e-4 * half[axis].max(1.0), "{shape:?}: the mesh spans {:?}..{:?}, half extents are {half:?}", mesh.min, mesh.max);
        }
    }
    // What the document refuses as a shape, the engine refuses as a solid: the two agree.
    for shape in [Shape::Torus { radius: 5.0, tube: 5.0 }, Shape::Sphere { radius: 0.0 }, Shape::Cone { radius: 10.0, top_radius: -1.0, height: 5.0 }, Shape::Cylinder { radius: 1.0, height: f64::NAN }] {
        assert!(engine.build(&shape.to_solid()).is_err(), "{shape:?}");
        let mut doc = Document::new();
        let id = doc.add(shape.kind());
        doc.set_shape(id, shape.clone());
        assert_eq!(doc.item(id).unwrap().shape().unwrap(), &Shape::default_of(shape.kind()), "{shape:?} was not refused");
    }
    assert_eq!(Shape::Cylinder { radius: 2.0, height: 3.0 }.to_solid(), Solid::Cylinder { radius: 2.0, top_radius: 2.0, height: 3.0 });
}

#[test]
fn added_items_are_named_coloured_and_placed() {
    let mut doc = Document::new();
    assert!(doc.items().is_empty() && !doc.is_modified() && !doc.can_undo() && !doc.can_redo());
    let a = doc.add(ShapeKind::Box);
    let b = doc.add(ShapeKind::Box);
    let c = doc.add(ShapeKind::Cylinder);
    let d = doc.add(ShapeKind::Sphere);
    let e = doc.add(ShapeKind::Box);
    assert_eq!(names(&doc), ["Box 1", "Box 2", "Cylinder 1", "Sphere 1", "Box 3"]);
    assert_eq!(doc.items().iter().map(|item| item.id).collect::<Vec<_>>(), [a, b, c, d, e]);
    assert!(doc.is_modified());

    // The first at x = 0; each next one 20 mm to the right of everything; all resting on the ground.
    let item = |id| doc.item(id).unwrap();
    assert_eq!(item(a).position, [0.0, 10.0, 0.0]);
    assert_eq!(item(b).position, [20.0 + 20.0 + 20.0, 10.0, 0.0]);
    assert_eq!(item(c).position, [80.0 + 20.0 + 15.0, 20.0, 0.0]);
    assert_eq!(item(d).position, [130.0 + 20.0 + 20.0, 20.0, 0.0]);
    assert_eq!(item(e).position, [190.0 + 20.0 + 20.0, 10.0, 0.0]);
    for item in doc.items() {
        let shape = item.shape().unwrap();
        assert_eq!(shape, &Shape::default_of(shape.kind()));
        assert_eq!(item.position[1], shape.half_extents()[1], "{} rests on the ground", item.name);
        assert_eq!((item.rotation, item.visible), ([0.0; 3], true));
    }

    // Colours come from a palette of 8, in turn.
    let mut doc = Document::new();
    let colors: Vec<[u8; 3]> = (0..17)
        .map(|_| {
            let id = doc.add(ShapeKind::Sphere);
            doc.item(id).unwrap().color
        })
        .collect();
    let distinct: std::collections::HashSet<[u8; 3]> = colors.iter().copied().collect();
    assert_eq!(distinct.len(), 8);
    assert!((0..9).all(|i| colors[i] == colors[i + 8]), "the palette repeats after 8");
    for color in distinct {
        let (low, high) = (color.into_iter().min().unwrap(), color.into_iter().max().unwrap());
        assert!(low >= 100 && high <= 220 && high - low <= 100, "{color:?} is not a muted colour");
    }
}

#[test]
fn a_new_item_goes_right_of_whatever_is_there() {
    // Moved, turned, resized and hidden items all count.
    let mut doc = Document::new();
    let a = doc.add(ShapeKind::Box);
    doc.set_position(a, [100.0, 10.0, 50.0]);
    let b = doc.add(ShapeKind::Sphere);
    assert_eq!(doc.item(b).unwrap().position, [100.0 + 20.0 + 20.0 + 20.0, 20.0, 0.0]);
    doc.remove(&[b]);

    // Turned a quarter about Y, the 40 x 20 x 30 box reaches 15 mm along X, not 20.
    doc.set_rotation(a, [0.0, 90.0, 0.0]);
    let b = doc.add(ShapeKind::Sphere);
    assert!((doc.item(b).unwrap().position[0] - (100.0 + 15.0 + 20.0 + 20.0)).abs() < 1e-9);
    doc.remove(&[b]);

    doc.set_rotation(a, [0.0; 3]);
    doc.set_shape(a, Shape::Box { width: 400.0, height: 20.0, depth: 30.0 });
    doc.set_visible(a, false);
    let b = doc.add(ShapeKind::Sphere);
    assert_eq!(doc.item(b).unwrap().position[0], 100.0 + 200.0 + 20.0 + 20.0);

    // With everything removed, the next one starts at x = 0 again.
    doc.remove(&[a, b]);
    let c = doc.add(ShapeKind::Torus);
    assert_eq!(doc.item(c).unwrap().position, [0.0, 6.0, 0.0]);
}

#[test]
fn names_count_up_per_kind_without_repeating() {
    let mut doc = Document::new();
    let a = doc.add(ShapeKind::Box);
    let b = doc.add(ShapeKind::Box);
    doc.remove(&[a]);
    doc.add(ShapeKind::Box);
    assert_eq!(names(&doc), ["Box 2", "Box 3"], "the number runs on: no second \"Box 2\"");
    doc.rename(b, "Lid");
    doc.duplicate(&[b]);
    doc.add(ShapeKind::Box);
    doc.add(ShapeKind::Cone);
    assert_eq!(names(&doc), ["Lid", "Box 3", "Lid copy", "Box 4", "Cone 1"]);
}

#[test]
fn edits_change_the_item() {
    let mut doc = Document::new();
    let a = doc.add(ShapeKind::Box);
    let b = doc.add(ShapeKind::Cylinder);
    doc.rename(a, "Plate");
    doc.set_shape(a, Shape::Box { width: 100.0, height: 5.0, depth: 60.0 });
    doc.set_position(a, [1.0, 2.5, -3.0]);
    doc.set_rotation(a, [10.0, 20.0, 30.0]);
    doc.set_color(a, [1, 2, 3]);
    doc.set_visible(a, false);
    assert_eq!(*doc.item(a).unwrap(), Item { id: a, name: "Plate".into(), kind: Kind::Shape(Shape::Box { width: 100.0, height: 5.0, depth: 60.0 }), position: [1.0, 2.5, -3.0], rotation: [10.0, 20.0, 30.0], color: [1, 2, 3], density: 1., visible: false, pick_names: vec![], part_name: None, plane_link: None, suppressed: false });
    // A shape may change kind; the other item is untouched.
    doc.set_shape(a, Shape::Sphere { radius: 9.0 });
    assert_eq!(doc.item(a).unwrap().shape(), Some(&Shape::Sphere { radius: 9.0 }));
    assert_eq!(doc.item(b).unwrap().name, "Cylinder 1");
    assert_eq!(doc.item(b).unwrap().shape().unwrap(), &Shape::default_of(ShapeKind::Cylinder));

    doc.remove(&[a]);
    assert!(doc.item(a).is_none());
    assert_eq!(names(&doc), ["Cylinder 1"]);
}

#[test]
fn duplicate_copies_beside_the_original() {
    let mut doc = Document::new();
    let a = doc.add(ShapeKind::Box);
    let b = doc.add(ShapeKind::Torus);
    doc.set_rotation(b, [0.0, 0.0, 45.0]);
    doc.set_color(b, [9, 8, 7]);
    doc.set_visible(b, false);
    let before = doc.items().to_vec();
    let copies = doc.duplicate(&[b, 999, a]);
    assert_eq!(copies.len(), 2, "an id the document does not have is skipped");
    assert_eq!(doc.items()[..2], before[..], "the originals are untouched");
    for (copy, original) in copies.iter().zip([&before[1], &before[0]]) {
        let copy = doc.item(*copy).unwrap();
        assert!(copy.id != a && copy.id != b);
        assert_eq!(copy.name, format!("{} copy", original.name));
        assert_eq!(copy.position, [original.position[0] + 20.0, original.position[1], original.position[2] + 20.0]);
        assert_eq!((&copy.kind, copy.rotation, copy.color, copy.visible), (&original.kind, original.rotation, original.color, original.visible));
    }
    assert_eq!(names(&doc), ["Box 1", "Torus 1", "Torus 1 copy", "Box 1 copy"]);
    // Both copies are one step.
    assert!(doc.undo());
    assert_eq!(doc.items(), &before[..]);
}

#[test]
fn undo_and_redo_walk_through_every_earlier_state() {
    let mut doc = Document::new();
    let mut states = vec![doc.items().to_vec()];
    let mut revisions = vec![doc.revision()];
    let mut ids = Vec::new();
    // A mixed sequence: each closure is one edit, so one undo step.
    let edits: Vec<Box<dyn Fn(&mut Document, &mut Vec<ItemId>)>> = vec![
        Box::new(|doc, ids| ids.push(doc.add(ShapeKind::Box))),
        Box::new(|doc, ids| ids.push(doc.add(ShapeKind::Cylinder))),
        Box::new(|doc, ids| doc.set_position(ids[1], [10.0, 20.0, 5.0])),
        Box::new(|doc, ids| doc.set_rotation(ids[1], [90.0, 0.0, 0.0])),
        Box::new(|doc, ids| doc.set_shape(ids[1], Shape::Cylinder { radius: 4.0, height: 40.0 })),
        Box::new(|doc, ids| doc.rename(ids[0], "Base")),
        Box::new(|doc, ids| doc.set_color(ids[0], [10, 20, 30])),
        Box::new(|doc, ids| ids.extend(doc.duplicate(&[ids[0], ids[1]]))),
        Box::new(|doc, ids| doc.set_visible(ids[2], false)),
        Box::new(|doc, ids| {
            doc.remove(&[ids[0], ids[3]]);
        }),
        Box::new(|doc, ids| ids.push(doc.add(ShapeKind::Torus))),
        Box::new(|doc, ids| {
            doc.begin_group();
            doc.set_position(ids[2], [1.0, 1.0, 1.0]);
            doc.set_rotation(ids[2], [0.0, 45.0, 0.0]);
            doc.end_group();
        }),
        Box::new(|doc, ids| {
            doc.remove(&[ids[1], ids[2], ids[4]]);
        }),
    ];
    for edit in &edits {
        edit(&mut doc, &mut ids);
        assert_ne!(doc.items(), &states[states.len() - 1][..], "every edit of this test changes something");
        states.push(doc.items().to_vec());
        revisions.push(doc.revision());
    }
    assert!(revisions.windows(2).all(|pair| pair[0] < pair[1]), "the revision rises with every edit");
    assert!(doc.items().is_empty(), "the last edit removed what was left");

    // All the way back, one state per undo, and all the way forward again. Twice, to be sure.
    for _ in 0..2 {
        for step in (0..edits.len()).rev() {
            let revision = doc.revision();
            assert!(doc.can_undo());
            assert!(doc.undo());
            assert_eq!(doc.items(), &states[step][..], "after undoing edit {step}");
            assert!(doc.revision() > revision && doc.can_redo());
        }
        assert!(!doc.can_undo() && !doc.undo(), "nothing is left to undo");
        assert!(!doc.is_modified(), "back at the start, the document is as new");
        for step in 0..edits.len() {
            let revision = doc.revision();
            assert!(doc.can_redo());
            assert!(doc.redo());
            assert_eq!(doc.items(), &states[step + 1][..], "after redoing edit {step}");
            assert!(doc.revision() > revision && doc.can_undo());
        }
        assert!(!doc.can_redo() && !doc.redo(), "nothing is left to redo");
    }

    // Part of the way back and forth.
    for _ in 0..5 {
        doc.undo();
    }
    assert_eq!(doc.items(), &states[edits.len() - 5][..]);
    for _ in 0..3 {
        doc.redo();
    }
    assert_eq!(doc.items(), &states[edits.len() - 2][..]);
}

#[test]
fn a_group_is_one_undo_step() {
    let mut doc = Document::new();
    let a = doc.add(ShapeKind::Box);
    let start = doc.items().to_vec();
    // A drag: many small moves.
    doc.begin_group();
    for step in 1..=100 {
        let revision = doc.revision();
        doc.set_position(a, [f64::from(step), 10.0, 0.0]);
        assert!(doc.revision() > revision, "each move is a change to draw");
    }
    doc.end_group();
    assert_eq!(doc.item(a).unwrap().position, [100.0, 10.0, 0.0]);
    assert!(doc.undo());
    assert_eq!(doc.items(), &start[..], "one undo takes back the whole drag");
    assert!(doc.undo(), "the step before the drag is the add");
    assert!(doc.items().is_empty() && !doc.can_undo());
    assert!(doc.redo() && doc.redo() && !doc.can_redo());
    assert_eq!(doc.item(a).unwrap().position, [100.0, 10.0, 0.0]);

    // A group of different edits, and groups inside a group: still one step.
    let before = doc.items().to_vec();
    doc.begin_group();
    let b = doc.add(ShapeKind::Sphere);
    doc.begin_group();
    doc.rename(b, "Ball");
    doc.end_group();
    doc.set_color(a, [0, 0, 0]);
    doc.begin_group();
    doc.end_group();
    doc.remove(&[a]);
    doc.end_group();
    assert_eq!(names(&doc), ["Ball"]);
    assert!(doc.undo());
    assert_eq!(doc.items(), &before[..]);
    assert!(doc.redo());
    assert_eq!(names(&doc), ["Ball"]);

    // After the group, edits are steps of their own again.
    doc.rename(b, "Globe");
    doc.set_visible(b, false);
    assert!(doc.undo());
    assert_eq!((names(&doc), doc.item(b).unwrap().visible), (vec!["Globe"], true));
    assert!(doc.undo());
    assert_eq!(names(&doc), ["Ball"]);
}

#[test]
fn a_group_that_changes_nothing_records_nothing() {
    let mut doc = Document::new();
    let a = doc.add(ShapeKind::Box);
    let b = doc.add(ShapeKind::Box);
    assert!(doc.undo());
    let (revision, items) = (doc.revision(), doc.items().to_vec());

    // Empty.
    doc.begin_group();
    doc.end_group();
    // Only edits that change nothing (a click without a drag).
    doc.begin_group();
    doc.set_position(a, doc.item(a).unwrap().position);
    doc.end_group();
    // An end without a begin.
    doc.end_group();
    assert_eq!(doc.revision(), revision);
    assert!(doc.can_redo(), "nothing was recorded, so the undone add can still be redone");

    // Out and back to where it started: the view was redrawn on the way, but there is no step.
    doc.begin_group();
    doc.set_position(a, [5.0, 10.0, 0.0]);
    assert!(doc.can_undo() && !doc.can_redo(), "while the group is open, its change can be taken back");
    doc.set_position(a, items[0].position);
    doc.end_group();
    assert!(doc.revision() > revision);
    assert_eq!(doc.items(), &items[..]);
    assert!(doc.can_redo());
    assert!(doc.undo(), "the only step is still the first add");
    assert!(doc.items().is_empty() && !doc.can_undo());
    assert!(doc.redo() && doc.redo());
    assert!(doc.item(b).is_some());
}

#[test]
fn undo_inside_an_open_group_closes_it_first() {
    let mut doc = Document::new();
    let a = doc.add(ShapeKind::Box);
    let placed = doc.item(a).unwrap().position;
    doc.begin_group();
    doc.set_position(a, [7.0, 10.0, 0.0]);
    assert!(doc.undo(), "the open group is the step that is taken back");
    assert_eq!(doc.item(a).unwrap().position, placed);
    // The group is closed: what follows are ordinary steps, and its late end does nothing.
    doc.set_position(a, [8.0, 10.0, 0.0]);
    doc.set_position(a, [9.0, 10.0, 0.0]);
    doc.end_group();
    assert!(doc.undo());
    assert_eq!(doc.item(a).unwrap().position, [8.0, 10.0, 0.0]);
}

#[test]
fn an_edit_that_changes_nothing_records_nothing() {
    let mut doc = busy_document();
    let other = doc.add(ShapeKind::Box);
    assert!(doc.undo());
    let (revision, items) = (doc.revision(), doc.items().to_vec());
    for item in items.clone() {
        // The same values again.
        doc.rename(item.id, &item.name);
        doc.set_shape(item.id, item.shape().unwrap().clone());
        doc.set_position(item.id, item.position);
        doc.set_rotation(item.id, item.rotation);
        doc.set_color(item.id, item.color);
        doc.set_visible(item.id, item.visible);
        // Values that cannot be: ignored.
        doc.set_position(item.id, [0.0, f64::NAN, 0.0]);
        doc.set_rotation(item.id, [f64::INFINITY, 0.0, 0.0]);
        doc.set_shape(item.id, Shape::Sphere { radius: -1.0 });
        doc.set_shape(item.id, Shape::Torus { radius: 1.0, tube: 2.0 });
    }
    // Ids the document does not have (one of them from an add that was undone).
    for id in [other, 0, 9999] {
        doc.rename(id, "Ghost");
        doc.set_shape(id, Shape::Sphere { radius: 1.0 });
        doc.set_position(id, [1.0; 3]);
        doc.set_rotation(id, [1.0; 3]);
        doc.set_color(id, [1; 3]);
        doc.set_visible(id, false);
        doc.remove(&[id]);
        assert!(doc.duplicate(&[id]).is_empty());
    }
    doc.remove(&[]);
    assert!(doc.duplicate(&[]).is_empty());
    assert_eq!(doc.revision(), revision, "the revision did not move");
    assert_eq!(doc.items(), &items[..]);
    assert!(doc.can_redo(), "nothing was recorded, so the undone add can still be redone");
    assert!(doc.redo());
    assert!(doc.item(other).is_some());
}

#[test]
fn a_new_edit_clears_redo() {
    let mut doc = Document::new();
    let a = doc.add(ShapeKind::Box);
    doc.rename(a, "One");
    doc.rename(a, "Two");
    assert!(doc.undo() && doc.undo());
    assert!(doc.can_redo());
    doc.rename(a, "Three");
    assert!(!doc.can_redo() && !doc.redo());
    assert_eq!(names(&doc), ["Three"]);
    // Undo still goes back through what led here.
    assert!(doc.undo());
    assert_eq!(names(&doc), ["Box 1"]);
    assert!(doc.redo());
    assert_eq!(names(&doc), ["Three"]);
}

#[test]
fn history_is_capped() {
    let mut doc = Document::new();
    let a = doc.add(ShapeKind::Box);
    for step in 1..=500 {
        doc.set_position(a, [f64::from(step), 0.0, 0.0]);
    }
    let mut undone = 0;
    while doc.undo() {
        undone += 1;
    }
    assert_eq!(undone, 200);
    assert_eq!(doc.item(a).unwrap().position, [300.0, 0.0, 0.0], "the oldest steps were let go");
}

#[test]
fn ids_are_never_reused() {
    let mut doc = Document::new();
    let a = doc.add(ShapeKind::Box);
    let b = doc.add(ShapeKind::Box);
    doc.remove(&[b]);
    let c = doc.add(ShapeKind::Box);
    assert!(doc.undo());
    let d = doc.add(ShapeKind::Box);
    let e = doc.duplicate(&[a, d]);
    assert!(doc.undo());
    let f = doc.add(ShapeKind::Sphere);
    let mut all = vec![a, b, c, d, e[0], e[1], f];
    all.sort();
    all.dedup();
    assert_eq!(all.len(), 7, "seven items were made, each with an id of its own");
}

#[test]
fn modified_means_different_from_what_is_saved() {
    let folder = Folder::new("modified");
    let mut doc = Document::new();
    assert!(!doc.is_modified());
    let a = doc.add(ShapeKind::Box);
    assert!(doc.is_modified());
    doc.save(&folder.file("a.solid")).unwrap();
    assert!(!doc.is_modified(), "saving clears it");
    assert!(doc.can_undo(), "saving keeps the history");
    doc.set_color(a, [1, 2, 3]);
    assert!(doc.is_modified());
    assert!(doc.undo());
    assert!(!doc.is_modified(), "undone back to what was saved");
    assert!(doc.undo());
    assert!(doc.is_modified(), "undone past what was saved");
}

#[test]
fn json_round_trip_is_exact() {
    let doc = busy_document();
    let text = doc.to_json();
    let back = Document::from_json(&text).unwrap();
    assert_eq!(back.items(), doc.items());
    // Equality calls -0.0 and 0.0 the same; the file must not.
    for (a, b) in doc.items().iter().zip(back.items()) {
        let bits = |item: &Item| item.position.iter().chain(&item.rotation).map(|v| v.to_bits()).chain(item.shape().unwrap().params().iter().map(|(_, v)| v.to_bits())).collect::<Vec<u64>>();
        assert_eq!(bits(a), bits(b), "{}", a.name);
    }
    assert!(back.items()[1].position[0].is_sign_negative(), "-0.0 keeps its sign");
    assert_eq!(back.to_json(), text, "writing what was read gives the same file");
    assert!(!back.is_modified() && !back.can_undo() && !back.can_redo(), "an opened document is clean and has no history");

    // An empty document too.
    let empty = Document::from_json(&Document::new().to_json()).unwrap();
    assert!(empty.items().is_empty() && !empty.is_modified());
}

#[test]
fn the_file_is_readable_json() {
    let mut doc = Document::new();
    let a = doc.add(ShapeKind::Box);
    doc.add(ShapeKind::Cone);
    doc.rename(a, "Base \"A\"");
    let text = doc.to_json();
    let expected = r#"{
  "format": "solid-document",
  "version": 10,
  "units": "mm",
  "next_id": 3,
  "items": [
    {
      "id": 1,
      "name": "Base \"A\"",
      "shape": {"type": "box", "width": 40.0, "height": 20.0, "depth": 30.0},
      "position": [0.0, 10.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [138, 160, 186],
      "visible": true
    },
    {
      "id": 2,
      "name": "Cone 1",
      "shape": {"type": "cone", "radius": 15.0, "top_radius": 0.0, "height": 40.0},
      "position": [55.0, 20.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    }
  ]
}
"#;
    assert_eq!(text, expected);
    assert_eq!(Document::new().to_json(), "{\n  \"format\": \"solid-document\",\n  \"version\": 10,\n  \"units\": \"mm\",\n  \"next_id\": 1,\n  \"items\": []\n}\n");

    // A file written by hand, compact, with whole numbers and keys this version does not know.
    let by_hand = r#"{"format":"solid-document","version":1,"units":"mm","author":"me","items":[
        {"id":7,"name":"Ball","shape":{"type":"sphere","radius":12,"note":"round"},"position":[1,2,3],"rotation":[0,0,90],"color":[255,0,128],"visible":false,"layer":2},
        {"id":3,"name":"Ring","shape":{"type":"torus","radius":2e1,"tube":0.5},"position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true}]}"#;
    let mut doc = Document::from_json(by_hand).unwrap();
    assert_eq!(doc.items()[0], Item { id: 7, name: "Ball".into(), kind: Kind::Shape(Shape::Sphere { radius: 12.0 }), position: [1.0, 2.0, 3.0], rotation: [0.0, 0.0, 90.0], color: [255, 0, 128], density: 1., visible: false, pick_names: vec![], part_name: None, plane_link: None, suppressed: false });
    assert_eq!(doc.items()[1].shape(), Some(&Shape::Torus { radius: 20.0, tube: 0.5 }));
    assert_eq!(doc.add(ShapeKind::Box), 8, "without a \"next_id\", new ids start above the largest in the file");
    // A "next_id" that is too low (the file was edited by hand) does not lead to a second item 7.
    let mut doc = Document::from_json(&by_hand.replace("\"author\":\"me\"", "\"next_id\":2")).unwrap();
    assert_eq!(doc.add(ShapeKind::Box), 8);

    // Saved by an editor that puts a byte order mark in front.
    let marked = format!("\u{feff}{}", Document::new().to_json());
    assert!(Document::from_json(&marked).unwrap().items().is_empty());
}

#[test]
fn save_and_open() {
    let folder = Folder::new("save-and-open");
    let path = folder.file("part one.solid");
    let mut doc = busy_document();
    let ids: Vec<ItemId> = doc.items().iter().map(|item| item.id).collect();
    // Among the removed is the newest item: its id must not come back after opening.
    doc.remove(&[ids[1], ids[4]]);
    doc.save(&path).unwrap();
    assert!(!doc.is_modified());
    assert_eq!(folder.files(), ["part one.solid"], "no temporary file is left behind");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), doc.to_json());

    let mut opened = Document::open(&path).unwrap();
    assert_eq!(opened.items(), doc.items(), "the model comes back as it was, ids included");
    assert!(!opened.is_modified() && !opened.can_undo() && !opened.can_redo());
    assert_ne!(opened.revision(), doc.revision(), "an opened document is told apart from the one before");
    let added = opened.add(ShapeKind::Box);
    assert!(!ids.contains(&added), "a new id is none the document ever had: not even that of the item removed before the save");
    assert!(opened.is_modified());

    // Saving again replaces the file.
    opened.save(&path).unwrap();
    assert_eq!(folder.files(), ["part one.solid"]);
    assert_eq!(Document::open(&path).unwrap().items(), opened.items());
}

#[test]
fn files_that_cannot_be_opened_say_why() {
    let must_fail = |text: &str| match Document::from_json(text) {
        Ok(_) => panic!("this should not open: {text}"),
        Err(message) => message,
    };
    let item = r#"{"id":1,"name":"Box 1","shape":{"type":"box","width":40,"height":20,"depth":30},"position":[0,10,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true}"#;
    let file = |items: &str| format!(r#"{{"format":"solid-document","version":1,"units":"mm","items":[{items}]}}"#);
    assert!(Document::from_json(&file(item)).is_ok(), "the well-formed file these cases are made from opens");

    // Another format.
    for text in [r#"{"format":"something-else","version":1,"units":"mm","items":[]}"#, r#"{"version":1,"items":[]}"#, r#"{"format":7,"version":1,"items":[]}"#, "[]", "7", "\"solid-document\""] {
        assert_eq!(must_fail(text), "This is not a Solid document.", "{text}");
    }

    // A newer version.
    let next = crate::file::VERSION + 1;
    let message = must_fail(&format!(r#"{{"format":"solid-document","version":{next},"units":"mm","items":[],"extra":{{"deep":[1,2]}}}}"#));
    assert!(message.contains("newer version of Solid") && message.contains(&format!("version {next}")), "{message}");
    assert!(must_fail(r#"{"format":"solid-document","version":99999,"items":"whatever"}"#).contains("newer version of Solid"));

    // Broken JSON.
    let good = file(item);
    for text in ["", "   ", "{", "not json at all", &good[..good.len() - 1], &good[..good.len() / 2], &good.replace("\"visible\":true", "\"visible\":tru"), &format!("{good}{good}"), &good.replace("[0,10,0]", "[0,NaN,0]"), &good.replace("[0,10,0]", "[0,1e999,0]")] {
        let message = must_fail(text);
        assert!(message.starts_with("This is not a Solid document: its text is damaged or is not JSON"), "{text:?}: {message}");
    }

    // Well-formed JSON of the right format whose content is wrong: each message says where.
    let cases = [
        (r#"{"format":"solid-document","version":1,"units":"mm"}"#.to_string(), "list of items is missing"),
        (r#"{"format":"solid-document","version":1,"units":"mm","items":{}}"#.to_string(), "list of items is missing"),
        (r#"{"format":"solid-document","units":"mm","items":[]}"#.to_string(), "which file version"),
        (r#"{"format":"solid-document","version":"1","units":"mm","items":[]}"#.to_string(), "which file version"),
        (r#"{"format":"solid-document","version":0,"units":"mm","items":[]}"#.to_string(), "which file version"),
        (r#"{"format":"solid-document","version":-1,"units":"mm","items":[]}"#.to_string(), "which file version"),
        (r#"{"format":"solid-document","version":1,"units":"inch","items":[]}"#.to_string(), "millimetres"),
        (r#"{"format":"solid-document","version":1,"units":"mm","next_id":"3","items":[]}"#.to_string(), "\"next_id\" is not a whole number"),
        (r#"{"format":"solid-document","version":1,"units":"mm","next_id":-3,"items":[]}"#.to_string(), "\"next_id\" is not a whole number"),
        (file("7"), "item 1 has no \"id\""),
        (file(&format!("{item},{}", item.replace("\"id\":1", "\"id\":2").replace("\"name\":\"Box 1\",", ""))), "item 2 has no \"name\""),
        (file(&item.replace("\"id\":1", "\"id\":-1")), "item 1 has an \"id\""),
        (file(&item.replace("\"id\":1", "\"id\":1.5")), "item 1 has an \"id\""),
        (file(&format!("{item},{item}")), "two items have the id 1"),
        (file(&item.replace("\"name\":\"Box 1\"", "\"name\":5")), "\"name\" that is not text"),
        (file(&item.replace("\"type\":\"box\",", "")), "shape without a \"type\""),
        (file(&item.replace("\"type\":\"box\"", "\"type\":\"prism\"")), "does not know (\"prism\")"),
        (file(&item.replace("\"height\":20,", "")), "box without a number for \"height\""),
        (file(&item.replace("\"height\":20", "\"height\":\"tall\"")), "box without a number for \"height\""),
        (file(&item.replace("\"height\":20", "\"height\":0")), "sizes that do not make a solid"),
        (file(&item.replace("\"height\":20", "\"height\":-20")), "sizes that do not make a solid"),
        (file(&item.replace(r#"{"type":"box","width":40,"height":20,"depth":30}"#, r#"{"type":"torus","radius":5,"tube":5}"#)), "torus with sizes that do not make a solid"),
        (file(&item.replace(r#"{"type":"box","width":40,"height":20,"depth":30}"#, "\"box\"")), "shape without a \"type\""),
        (file(&item.replace("[0,10,0]", "[0,10]")), "\"position\" that is not three numbers"),
        (file(&item.replace("[0,10,0]", "[0,10,\"0\"]")), "\"position\" that is not three numbers"),
        (file(&item.replace("\"rotation\":[0,0,0]", "\"rotation\":0")), "\"rotation\" that is not three numbers"),
        (file(&item.replace("[1,2,3]", "[1,2,256]")), "\"color\""),
        (file(&item.replace("[1,2,3]", "[1,2.5,3]")), "\"color\""),
        (file(&item.replace("[1,2,3]", "[1,2,-3]")), "\"color\""),
        (file(&item.replace("\"visible\":true", "\"visible\":1")), "\"visible\" that is not true or false"),
    ];
    for (text, expected) in cases {
        let message = must_fail(&text);
        assert!(message.contains(expected), "{text}\n  said: {message}\n  expected it to mention: {expected}");
        assert!(message.starts_with("This ") && message.ends_with('.'), "a whole sentence: {message}");
    }
}

#[test]
fn open_and_save_report_file_problems() {
    let folder = Folder::new("file-problems");
    let fails = |result: Result<Document, String>| result.err().expect("this file should not open");

    let missing = folder.file("missing.solid");
    let message = fails(Document::open(&missing));
    assert!(message.starts_with(&format!("Could not open \"{}\". ", missing.display())) && message.ends_with('.'), "{message}");

    let other = folder.file("other.json");
    std::fs::write(&other, r#"{"format":"something-else","version":1}"#).unwrap();
    assert_eq!(fails(Document::open(&other)), format!("Could not open \"{}\". This is not a Solid document.", other.display()));

    let newer = folder.file("newer.solid");
    std::fs::write(&newer, format!(r#"{{"format":"solid-document","version":{},"units":"mm","items":[]}}"#, crate::file::VERSION + 1)).unwrap();
    assert!(fails(Document::open(&newer)).contains("saved by a newer version of Solid"));

    let broken = folder.file("broken.solid");
    std::fs::write(&broken, &Document::new().to_json()[..20]).unwrap();
    assert!(fails(Document::open(&broken)).contains("damaged or is not JSON"));

    let binary = folder.file("binary.solid");
    std::fs::write(&binary, [0xff, 0xfe, 0x00, 0x80, 0xc3]).unwrap();
    assert!(fails(Document::open(&binary)).contains("damaged or is not JSON"), "bytes that are not text");

    // Saving where a file cannot go fails, says so, and leaves the document modified.
    let mut doc = Document::new();
    doc.add(ShapeKind::Box);
    let nowhere = folder.file("no-such-folder").join("a.solid");
    let message = doc.save(&nowhere).unwrap_err();
    assert!(message.starts_with(&format!("Could not save \"{}\". ", nowhere.display())) && message.ends_with('.'), "{message}");
    assert!(doc.is_modified());
    // A folder is in the way: the rename fails, and the temporary file is cleaned up.
    let taken = folder.file("taken");
    std::fs::create_dir(&taken).unwrap();
    std::fs::write(taken.join("keep.txt"), "x").unwrap();
    assert!(doc.save(&taken).is_err() && doc.is_modified());
    assert_eq!(folder.files(), ["binary.solid", "broken.solid", "newer.solid", "other.json", "taken"]);
}

#[test]
fn revisions_are_not_shared_between_documents() {
    let mut a = Document::new();
    let mut b = Document::new();
    assert_ne!(a.revision(), b.revision());
    let mut seen = std::collections::HashSet::from([a.revision(), b.revision()]);
    for _ in 0..10 {
        a.add(ShapeKind::Box);
        b.add(ShapeKind::Box);
        assert!(seen.insert(a.revision()) && seen.insert(b.revision()));
    }
    let opened = Document::from_json(&a.to_json()).unwrap();
    assert!(seen.insert(opened.revision()));
}

fn item_ids(items: Vec<&Item>) -> Vec<ItemId> {
    items.into_iter().map(|item| item.id).collect()
}

#[test]
fn combining_two_roots_makes_a_new_root_and_keeps_its_inputs_in_order() {
    let mut doc = Document::new();
    let a = doc.add(ShapeKind::Box);
    let b = doc.add(ShapeKind::Cylinder);
    let c = doc.add(ShapeKind::Sphere);
    doc.set_color(b, [12, 34, 56]);
    doc.set_visible(b, false);
    doc.set_rotation(b, [15.0, 35.0, 55.0]);
    let before = doc.items().to_vec();
    assert_eq!(item_ids(doc.roots()), [a, b, c]);
    assert_eq!(doc.parent_of(a), None);
    assert!(doc.inputs_of(a).is_empty());

    let union = doc.combine(CombineMode::Union, &[b, a]).unwrap();
    assert_eq!(item_ids(doc.roots()), [c, union]);
    assert_eq!(doc.parent_of(a), Some(union));
    assert_eq!(doc.parent_of(b), Some(union));
    assert_eq!(doc.parent_of(union), None);
    assert_eq!(item_ids(doc.inputs_of(union)), [b, a]);
    assert_eq!(&doc.items()[..3], before);
    let item = doc.item(union).unwrap();
    assert_eq!(item.name, "Union 1");
    assert_eq!(item.kind, Kind::Combine { mode: CombineMode::Union, inputs: vec![b, a], end: ExtrusionEnd::Blind, negative_default: false });
    assert_eq!(item.shape(), None);
    assert_eq!(item.color, [12, 34, 56]);
    assert!(item.visible);
    assert_eq!((item.position, item.rotation), ([0.0; 3], [0.0; 3]));
    assert_eq!(doc.volume_of(union), None);
    assert_eq!(doc.volume_of(a), Some(24000.0));
    assert_eq!(doc.solid_of(a), Some(Shape::default_of(ShapeKind::Box).to_solid()));
    assert_eq!(doc.solid_of(999), None);
    assert_eq!(doc.volume_of(999), None);
}

#[test]
fn four_roots_can_be_combined_and_combinations_can_be_inputs() {
    let mut doc = Document::new();
    let [a, b, c, d, e, f] = [ShapeKind::Box; 6].map(|kind| doc.add(kind));
    let inner = doc.combine(CombineMode::Union, &[b, d, a, c]).unwrap();
    assert_eq!(item_ids(doc.inputs_of(inner)), [b, d, a, c]);
    let second = doc.combine(CombineMode::Union, &[e, f]).unwrap();
    assert_eq!(doc.item(second).unwrap().name, "Union 2");
    doc.set_position(inner, [50.0, -3.0, 10.0]);
    doc.set_rotation(inner, [10.0, 0.0, 30.0]);
    let nested_solid = doc.solid_of(inner).unwrap();
    let outer = doc.combine(CombineMode::Intersect, &[inner, second]).unwrap();
    assert_eq!(doc.item(outer).unwrap().name, "Intersect 1");
    assert_eq!(item_ids(doc.roots()), [outer]);
    assert_eq!(doc.parent_of(d), Some(inner));
    assert_eq!(doc.parent_of(inner), Some(outer));
    assert_eq!(item_ids(doc.inputs_of(outer)), [inner, second]);
    doc.set_position(outer, [-60.0, 0.0, 0.0]);
    let Some(Solid::Boolean { mode, a, tools }) = doc.solid_of(outer) else {
        panic!("the outer item should build a boolean in its own frame");
    };
    assert_eq!(mode, solid_engine::BoolMode::Intersection);
    assert_eq!(*a, Solid::Placed {
        solid: Box::new(nested_solid),
        position: [50.0, -3.0, 10.0],
        rotation: [10.0, 0.0, 30.0],
    });
    assert_eq!(tools, [Solid::Placed {
        solid: Box::new(doc.solid_of(second).unwrap()),
        position: [0.0; 3],
        rotation: [0.0; 3],
    }]);
}

#[test]
fn combining_refuses_too_few_duplicate_missing_and_non_root_ids() {
    let mut doc = Document::new();
    let [a, b, c] = [ShapeKind::Box; 3].map(|kind| doc.add(kind));
    let revision = doc.revision();
    for ids in [&[][..], &[a], &[a, a], &[a, b, a], &[a, 999]] {
        assert_eq!(doc.combine(CombineMode::Union, ids), None, "{ids:?}");
        assert_eq!(doc.revision(), revision);
    }
    let union = doc.combine(CombineMode::Union, &[a, b]).unwrap();
    let revision = doc.revision();
    assert_eq!(doc.combine(CombineMode::Cut, &[c, a]), None);
    assert_eq!(doc.revision(), revision);
    assert_eq!(item_ids(doc.roots()), [c, union]);
}

fn plate_with_four_holes() -> (Document, ItemId, [ItemId; 4]) {
    let mut doc = Document::new();
    let plate = doc.add(ShapeKind::Box);
    doc.set_shape(plate, Shape::Box { width: 40.0, height: 5.0, depth: 30.0 });
    doc.set_position(plate, [0.0, 2.5, 0.0]);
    let holes = [[-12.0, 2.5, -8.0], [12.0, 2.5, -8.0], [-12.0, 2.5, 8.0], [12.0, 2.5, 8.0]]
        .map(|position| {
            let hole = doc.add(ShapeKind::Cylinder);
            doc.set_shape(hole, Shape::Cylinder { radius: 3.0, height: 10.0 });
            doc.set_position(hole, position);
            hole
        });
    (doc, plate, holes)
}

#[test]
fn four_through_holes_cut_the_expected_volume_even_when_hidden() {
    let (mut doc, plate, holes) = plate_with_four_holes();
    doc.set_visible(holes[0], false);
    let cut = doc.combine(CombineMode::Cut, &[plate, holes[0], holes[1], holes[2], holes[3]]).unwrap();
    assert_eq!(doc.item(cut).unwrap().name, "Cut 1");
    assert_eq!(item_ids(doc.roots()), [cut]);
    let volume = MeshEngine::new().build(&doc.solid_of(cut).unwrap()).unwrap().volume;
    let exact = 40.0 * 30.0 * 5.0 - 4.0 * PI * 3.0 * 3.0 * 5.0;
    assert!((volume - exact).abs() <= 0.01 * exact, "mesh volume {volume}, exact {exact}");
}

#[test]
fn editing_a_hole_rebuilds_the_plate() {
    let (mut doc, plate, holes) = plate_with_four_holes();
    let cut = doc.combine(CombineMode::Cut, &[plate, holes[0], holes[1], holes[2], holes[3]]).unwrap();
    let before = doc.solid_of(cut).unwrap();
    let mut engine = MeshEngine::new();
    let volume_before = engine.build(&before).unwrap().volume;

    doc.set_shape(holes[0], Shape::Cylinder { radius: 4.0, height: 10.0 });
    let wider = doc.solid_of(cut).unwrap();
    assert_ne!(wider, before);
    let volume_wider = engine.build(&wider).unwrap().volume;
    assert!(volume_wider < volume_before);

    doc.set_position(holes[0], [70.0, 2.5, 0.0]);
    let moved = doc.solid_of(cut).unwrap();
    assert_ne!(moved, wider);
    assert!(engine.build(&moved).unwrap().volume > volume_before);

    doc.rename(holes[1], "Drill");
    doc.set_color(holes[1], [7, 11, 13]);
    doc.set_rotation(holes[1], [30.0, 0.0, 0.0]);
    let drill = doc.item(holes[1]).unwrap();
    assert_eq!(drill.name, "Drill");
    assert_eq!(drill.color, [7, 11, 13]);
    assert_eq!(drill.rotation, [30.0, 0.0, 0.0]);
    let turned = doc.solid_of(cut).unwrap();
    assert_ne!(turned, moved);

    let revision = doc.revision();
    doc.set_shape(cut, Shape::Sphere { radius: 10.0 });
    assert_eq!(doc.revision(), revision);
    assert_eq!(doc.solid_of(cut), Some(turned));
}

#[test]
fn a_new_shape_goes_to_the_right_of_a_translated_combination() {
    let mut doc = Document::new();
    let [a, b] = [ShapeKind::Box; 2].map(|kind| doc.add(kind));
    let union = doc.combine(CombineMode::Union, &[a, b]).unwrap();
    doc.set_position(union, [-200.0, 0.0, 0.0]);
    let sphere = doc.add(ShapeKind::Sphere);
    assert_eq!(doc.item(sphere).unwrap().position, [-80.0, 20.0, 0.0]);
}

#[test]
fn removing_inputs_keeps_the_base_and_at_least_one_tool() {
    let mut doc = Document::new();
    let [a, b, c, d] = [ShapeKind::Box; 4].map(|kind| doc.add(kind));
    let cut = doc.combine(CombineMode::Cut, &[a, b, c, d]).unwrap();
    let revision = doc.revision();
    assert!(doc.remove(&[a, 999]).is_empty());
    assert_eq!(doc.revision(), revision);

    assert_eq!(doc.remove(&[a, d, d, c, b, 999]), [d, c]);
    assert_eq!(item_ids(doc.inputs_of(cut)), [a, b]);
    assert!(doc.item(c).is_none());
    assert!(doc.item(d).is_none());
    let revision = doc.revision();
    assert!(doc.remove(&[b]).is_empty());
    assert_eq!(doc.revision(), revision);
}

#[test]
fn removing_a_combination_removes_its_whole_subtree() {
    let mut doc = Document::new();
    let [a, b, c, d, separate] = [ShapeKind::Box; 5].map(|kind| doc.add(kind));
    let inner = doc.combine(CombineMode::Union, &[a, b]).unwrap();
    let other = doc.combine(CombineMode::Union, &[c, d]).unwrap();
    let cut = doc.combine(CombineMode::Cut, &[separate, inner, other]).unwrap();
    assert_eq!(doc.remove(&[a, inner]), [a, inner]);
    assert!(doc.item(b).is_none());
    assert_eq!(item_ids(doc.inputs_of(cut)), [separate, other]);

    let untouched = doc.add(ShapeKind::Cylinder);
    assert_eq!(doc.remove(&[cut]), [cut]);
    assert_eq!(item_ids(doc.roots()), [untouched]);
    assert_eq!(doc.items().len(), 1);
}

#[test]
fn duplicating_a_combination_copies_and_remaps_its_subtree() {
    let mut doc = Document::new();
    let [a, b, c] = [ShapeKind::Box; 3].map(|kind| doc.add(kind));
    doc.set_rotation(a, [10.0, 20.0, 30.0]);
    doc.set_color(a, [10, 20, 30]);
    doc.set_visible(a, false);
    let inner = doc.combine(CombineMode::Union, &[a, b]).unwrap();
    doc.set_position(inner, [2.0, 4.0, 8.0]);
    let cut = doc.combine(CombineMode::Cut, &[inner, c]).unwrap();
    let before = doc.items().to_vec();

    let revision = doc.revision();
    assert!(doc.duplicate(&[inner, a]).is_empty());
    assert_eq!(doc.revision(), revision);

    let copies = doc.duplicate(&[cut, c]);
    assert_eq!(copies.len(), 1);
    let copy = copies[0];
    assert_eq!(item_ids(doc.roots()), [cut, copy]);
    assert_eq!(&doc.items()[..before.len()], before);
    assert_eq!(doc.items().len(), 2 * before.len());
    let copy_root = doc.item(copy).unwrap();
    assert_eq!(copy_root.name, "Cut 1 copy");
    assert_eq!(copy_root.position, [20.0, 0.0, 20.0]);
    assert_eq!(doc.solid_of(copy), doc.solid_of(cut));

    let inputs = doc.inputs_of(copy);
    assert_eq!(inputs.len(), 2);
    let copy_inner = inputs[0].id;
    let copy_leaves = doc.inputs_of(copy_inner);
    assert_eq!(copy_leaves.len(), 2);
    let copy_a = copy_leaves[0];
    assert!(!before.iter().any(|item| item.id == copy_a.id));
    assert_eq!(doc.parent_of(copy_a.id), Some(copy_inner));
    assert_eq!(copy_a.name, "Box 4");
    assert_eq!(copy_a.color, [10, 20, 30]);
    assert!(!copy_a.visible);
    let copy_a = copy_a.id;

    let copied = doc.items().to_vec();
    assert!(doc.undo());
    assert_eq!(doc.items(), before);
    assert!(doc.redo());
    assert_eq!(doc.items(), copied);
    doc.set_position(copy_a, [5.0, 0.0, -5.0]);
    assert_ne!(doc.solid_of(copy), doc.solid_of(cut));
    assert_eq!(&doc.items()[..before.len()], before);
}

#[test]
fn combine_input_edits_and_removal_undo_and_redo_as_single_steps() {
    let mut doc = Document::new();
    let [a, b, c] = [ShapeKind::Box; 3].map(|kind| doc.add(kind));
    let before = doc.items().to_vec();
    let cut = doc.combine(CombineMode::Cut, &[a, b, c]).unwrap();
    let combined = doc.items().to_vec();
    doc.set_shape(b, Shape::Sphere { radius: 4.0 });
    let edited = doc.items().to_vec();
    doc.remove(&[c]);
    let removed = doc.items().to_vec();
    assert_eq!(doc.item(cut).unwrap().kind, Kind::Combine { mode: CombineMode::Cut, inputs: vec![a, b], end: ExtrusionEnd::Blind, negative_default: false });
    assert_eq!(item_ids(doc.inputs_of(cut)), [a, b]);

    for snapshot in [&edited, &combined, &before] {
        assert!(doc.undo());
        assert_eq!(doc.items(), snapshot);
    }
    assert_eq!(item_ids(doc.roots()), [a, b, c]);
    for snapshot in [&combined, &edited, &removed] {
        assert!(doc.redo());
        assert_eq!(doc.items(), snapshot);
    }
    assert_eq!(item_ids(doc.inputs_of(cut)), [a, b]);
}

#[test]
fn a_nested_document_saves_and_reopens_with_its_input_order_and_placements() {
    let folder = Folder::new("nested");
    let path = folder.file("nest.solid");
    let mut doc = Document::new();
    let [a, b, c, d] = [ShapeKind::Box; 4].map(|kind| doc.add(kind));
    let union = doc.combine(CombineMode::Union, &[b, d]).unwrap();
    let cut = doc.combine(CombineMode::Cut, &[a, union]).unwrap();
    let intersect = doc.combine(CombineMode::Intersect, &[cut, c]).unwrap();
    doc.set_position(cut, [10.0, 20.0, 30.0]);
    doc.set_rotation(union, [-90.0, 20.0, 50.0]);
    doc.set_visible(b, false);
    doc.save(&path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains(r#""version": 10"#));
    assert!(text.contains(r#""combine": {"mode": "union", "inputs": [2, 4]}"#));
    assert!(text.contains(r#""combine": {"mode": "cut", "inputs": [1, 5]}"#));
    assert!(text.contains(r#""combine": {"mode": "intersect", "inputs": [6, 3]}"#));
    let back = Document::open(&path).unwrap();
    assert_eq!(back.items(), doc.items());
    assert_eq!(back.to_json(), text);
    assert_eq!(back.solid_of(intersect), doc.solid_of(intersect));
    assert_eq!(item_ids(back.roots()), [intersect]);
    assert_eq!(item_ids(back.inputs_of(union)), [b, d]);
    assert_eq!(back.parent_of(union), Some(cut));
    assert!(!back.is_modified() && !back.can_undo());
}

#[test]
fn a_version_one_file_opens_with_its_items_unchanged() {
    let folder = Folder::new("v1");
    let path = folder.file("v1.solid");
    let text = r#"{
        "format": "solid-document", "version": 1, "units": "mm", "next_id": 42,
        "items": [
            {"id": 7, "name": "Plate", "shape": {"type": "box", "width": 40, "height": 5, "depth": 30},
             "position": [3, 2.5, -7], "rotation": [0, 90, 0], "color": [22, 33, 44], "visible": false}
        ]
    }"#;
    std::fs::write(&path, text).unwrap();
    let mut doc = Document::open(&path).unwrap();
    assert_eq!(doc.items(), &[Item {
        id: 7,
        name: "Plate".into(),
        kind: Kind::Shape(Shape::Box { width: 40.0, height: 5.0, depth: 30.0 }),
        position: [3.0, 2.5, -7.0],
        rotation: [0.0, 90.0, 0.0],
        density: 1.,
        part_name: None, plane_link: None,
        color: [22, 33, 44],
        visible: false,
        pick_names: vec![], suppressed: false,
    }]);
    assert_eq!(item_ids(doc.roots()), [7]);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    assert!(!doc.is_modified() && !doc.can_undo());
    assert!(doc.to_json().contains(r#""version": 10"#));
    assert_eq!(doc.add(ShapeKind::Sphere), 42);
}

const BOX_JSON: &str = r#""shape":{"type":"box","width":4,"height":5,"depth":6}"#;

fn version_two_file(entries: &[(ItemId, &str)]) -> String {
    let items = entries.iter().map(|(id, kind)| {
        format!(r#"{{"id":{id},"name":"Item {id}",{kind},"position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true}}"#)
    }).collect::<Vec<_>>().join(",");
    format!(r#"{{"format":"solid-document","version":2,"items":[{items}]}}"#)
}

fn assert_file_error(entries: &[(ItemId, &str)], expected: &str) {
    let text = version_two_file(entries);
    let message = Document::from_json(&text).err().expect("the invalid document should not open");
    assert!(message.contains(expected), "{message:?} should mention {expected:?}");
}

#[test]
fn a_file_refers_only_to_inputs_that_exist() {
    assert_file_error(
        &[(1, BOX_JSON), (2, r#""combine":{"mode":"union","inputs":[1,99]}"#)],
        "body 99 does not exist",
    );
}

#[test]
fn a_file_cannot_use_an_input_twice() {
    assert_file_error(
        &[
            (1, BOX_JSON), (2, BOX_JSON), (3, BOX_JSON),
            (4, r#""combine":{"mode":"union","inputs":[1,2]}"#),
            (5, r#""combine":{"mode":"cut","inputs":[3,2]}"#),
        ],
        "item 2 is used by more than one combination",
    );
    assert_file_error(
        &[(1, BOX_JSON), (2, r#""combine":{"mode":"union","inputs":[1,1]}"#)],
        "lists item 1 more than once",
    );
}

#[test]
fn a_file_cannot_have_a_combination_with_fewer_than_two_inputs() {
    assert_file_error(
        &[(1, BOX_JSON), (2, r#""combine":{"mode":"intersect","inputs":[1]}"#)],
        "needs at least two bodies",
    );
}

#[test]
fn a_file_cannot_have_a_cycle_even_beside_a_valid_root() {
    assert_file_error(
        &[
            (1, BOX_JSON), (2, BOX_JSON), (3, BOX_JSON),
            (4, r#""combine":{"mode":"union","inputs":[1,5]}"#),
            (5, r#""combine":{"mode":"cut","inputs":[4,2]}"#),
        ],
        "cycle",
    );
    assert_file_error(
        &[(1, BOX_JSON), (2, r#""combine":{"mode":"union","inputs":[2,1]}"#)],
        "cycle",
    );
}

#[test]
fn duplicating_features_numbers_each_copied_input_across_the_whole_batch() {
    use solid_engine::{Plane, Outline};
    let mut doc = Document::new();
    let roots = [0., 20.].map(|x| {
        let sketch = doc.add_sketch(Plane::Xy);
        doc.sketch_add(sketch, Outline::Circle { center: [x, 0.], radius: 3. }).unwrap();
        doc.extrude(sketch, 10.).unwrap()
    });
    let cut = doc.combine(CombineMode::Cut, &roots).unwrap();
    let copy = doc.duplicate(&[cut])[0];
    let inputs = doc.inputs_of(copy);
    assert_eq!([&inputs[0].name, &inputs[1].name], ["Extrude 3", "Extrude 4"]);
    assert_eq!(doc.inputs_of(inputs[0].id)[0].name, "Sketch 3");
    assert_eq!(doc.inputs_of(inputs[1].id)[0].name, "Sketch 4");
}

#[test]
fn a_copied_cut_and_its_own_cut_input_get_distinct_numbers() {
    let mut doc = Document::new();
    let [a, b, c, d] = [ShapeKind::Box; 4].map(|kind| doc.add(kind));
    let inner = doc.combine(CombineMode::Cut, &[a, b]).unwrap();
    let middle = doc.combine(CombineMode::Cut, &[inner, c]).unwrap();
    let outer = doc.combine(CombineMode::Cut, &[middle, d]).unwrap();
    let copy = doc.duplicate(&[outer])[0];
    let middle = doc.inputs_of(copy)[0];
    let inner = doc.inputs_of(middle.id)[0];
    let mut names = [middle.name.as_str(), inner.name.as_str()];
    names.sort();
    assert_eq!(names, ["Cut 4", "Cut 5"]);
}

#[cfg(unix)]
#[test]
fn save_follows_relative_symlinks() {
    let folder = Folder::new("save-through-link");
    let target = folder.file("part.solid");
    let alias = folder.file("alias.solid");
    Document::new().save(&target).unwrap();
    std::os::unix::fs::symlink("part.solid", &alias).unwrap();
    let mut doc = Document::open(&alias).unwrap();
    doc.add(ShapeKind::Box);
    doc.save(&alias).unwrap();
    assert!(alias.is_symlink());
    assert_eq!(Document::open(&target).unwrap().items(), doc.items());
    std::fs::remove_file(&target).unwrap();
    doc.add(ShapeKind::Sphere);
    doc.save(&alias).unwrap();
    assert!(alias.is_symlink());
    assert_eq!(Document::open(&target).unwrap().items(), doc.items());
}

#[test]
fn save_accepts_a_255_byte_document_name() {
    let folder = Folder::new("long-save-name");
    let path = folder.file(&format!("{}.solid", "x".repeat(249)));
    std::fs::write(&path, Document::new().to_json()).unwrap();
    let mut doc = Document::open(&path).unwrap();
    doc.add(ShapeKind::Box);
    doc.save(&path).unwrap();
    assert_eq!(Document::open(&path).unwrap().items(), doc.items());
}

#[test]
fn changing_height_keeps_an_unrotated_grounded_primitive_on_the_ground_in_one_step() {
    for (kind, index) in [(ShapeKind::Box, 1), (ShapeKind::Cylinder, 1), (ShapeKind::Cone, 2)] {
        let mut doc = Document::new();
        let id = doc.add(kind);
        let original = doc.item(id).unwrap().clone();
        let Kind::Shape(shape) = &original.kind else { unreachable!() };
        let taller = shape.with_param(index, 70.).unwrap();
        doc.set_shape(id, taller.clone());
        assert_eq!(doc.item(id).unwrap().position, [0., 35., 0.]);
        assert!(doc.undo());
        assert_eq!(doc.item(id).unwrap(), &original);
        for (y, rotation) in [(45., [0.; 3]), (original.position[1], [0., 15., 0.])] {
            doc.set_position(id, [0., y, 0.]);
            doc.set_rotation(id, rotation);
            doc.set_shape(id, taller.clone());
            assert_eq!(doc.item(id).unwrap().position[1], y);
            assert!(doc.undo());
        }
    }
}

#[test]
fn a_nested_cylinder_uses_world_ground_when_its_height_changes() {
    let mut doc = Document::new();
    let id = doc.add(ShapeKind::Cylinder);
    let other = doc.add(ShapeKind::Box);
    let parent = doc.combine(CombineMode::Union, &[id, other]).unwrap();
    doc.set_position(parent, [0., 10., 0.]);
    doc.set_position(id, [0., 10., 0.]);
    doc.set_shape(id, Shape::Cylinder { radius: 15., height: 70. });
    assert_eq!(doc.item(id).unwrap().position[1], 25.);
    assert!(doc.undo());
    assert_eq!(doc.item(id).unwrap().position[1], 10.);
}

#[test]
fn exact_primitive_volumes_match_each_shapes_formula() {
    for shape in KINDS.map(Shape::default_of).into_iter().chain([Shape::Cone {radius:4.,top_radius:8.,height:3.}]) {
        let mesh=MeshEngine::new().build(&shape.to_solid()).unwrap();
        if std::env::var_os("SOLID_ENGINE").is_some_and(|v| v=="mesh") {
            let preview = MeshEngine::mesh_only().build(&shape.to_solid()).unwrap();
            assert!(!mesh.exact);
            assert_eq!(mesh.volume, preview.volume);
        } else {
            assert!(mesh.exact && (mesh.volume-shape.volume()).abs()<shape.volume()*1e-6);
        }
    }
}

#[test]
fn multi_item_history_names_the_created_feature_deleted_part_and_grouped_move() {
    let mut doc=Document::new();
    let a=doc.add(ShapeKind::Box);
    let b=doc.add(ShapeKind::Cylinder);
    doc.begin_group();
    doc.set_position(a,[12.;3]);
    doc.set_position(b,[15.;3]);
    doc.end_group();
    assert_eq!(doc.undo_description().as_deref(),Some("move of Box 1 and Cylinder 1"));
    let c=doc.combine(CombineMode::Cut,&[a,b]).unwrap();
    doc.remove(&[c]);
    assert_eq!(doc.undo_description().as_deref(),Some("deletion of the part Cut 1 (3 items)"));
    doc.undo();
    assert_eq!(doc.redo_description().as_deref(),Some("deletion of the part Cut 1 (3 items)"));
}

#[test]
fn density_is_optional_in_files_and_belongs_to_the_body_through_undo_and_finishing() {
    let mut doc = Document::new();
    let a = doc.add(ShapeKind::Box);
    let before = doc.to_json();
    assert!(!before.contains("density"));
    for bad in [0., -1., f64::NAN, f64::INFINITY] {
        assert!(!doc.set_density(a, bad));
    }
    assert!(doc.set_density(a, 7.85));
    let saved = doc.to_json();
    assert!(saved.contains("\"version\": 18") && saved.contains("\"density\": 7.85"));
    assert_eq!(Document::from_json(&saved).unwrap().item(a).unwrap().density, 7.85);
    assert!(Document::from_json(&saved.replace("7.85", "-1")).is_err());
    let round = doc.fillet(a, 1., vec![]).unwrap();
    assert_eq!(doc.item(round).unwrap().density, 7.85);
    assert!(doc.undo());
    assert!(doc.undo());
    assert_eq!(doc.items(), Document::from_json(&before).unwrap().items());
    assert!(!doc.to_json().contains("density"));
}
