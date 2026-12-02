//! Run each edit on the document reopened after the preceding edit.
use super::*;
use solid_engine::{Curve, Plane, Segment};
use solid_model::{DrawRelation, LooseCurve, SketchDatum, SketchPoint::At, SketchRowDirection};
use std::path::PathBuf;

struct EditFile {
    doc: Document,
    path: PathBuf,
}

impl EditFile {
    fn edit<T>(&mut self, name: &str, edit: impl FnOnce(&mut Document) -> Result<T, String>) -> T {
        let value = edit(&mut self.doc).unwrap_or_else(|reason| panic!("{name}: {reason}"));
        self.doc = self.reopen(name);
        value
    }

    fn reopen(&mut self, name: &str) -> Document {
        self.doc
            .save(&self.path)
            .unwrap_or_else(|reason| panic!("Save after {name}: {reason}"));
        let opened = Document::open(&self.path);
        std::fs::remove_file(&self.path).unwrap();
        let opened = opened.unwrap_or_else(|reason| panic!("Open after {name}: {reason}"));
        assert_eq!(
            opened.to_json(),
            self.doc.to_json(),
            "Round-trip after {name}"
        );
        opened
    }

    fn outline(&self, sk: u64, oid: u64) -> Vec<u32> {
        sketch_data(&self.doc, sk)
            .outlines
            .iter()
            .find(|r| r.0 == oid)
            .unwrap()
            .1
            .clone()
    }

    fn curve(&self, sk: u64, id: u32) -> Curve {
        sketch_data(&self.doc, sk)
            .curves
            .iter()
            .find(|r| r.0 == id)
            .unwrap()
            .1
    }

    fn drawing(&mut self, sk: u64) {
        let path = self.edit("draw a line and a three-point arc", |d| {
            d.sketch_add_path(
                sk,
                [0., 0.],
                &[
                    Segment::Line { to: [10., 0.] },
                    Segment::Arc {
                        through: [15., 5.],
                        to: [10., 10.],
                    },
                ],
                &[DrawRelation::Horizontal(0)],
            )
        });
        let end = self.curve(sk, path[1]).ends().unwrap().1;
        self.edit("continue a path from a shared endpoint", |d| {
            d.sketch_add_path(
                sk,
                [10., 10.],
                &[Segment::Line { to: [30., 10.] }],
                &[DrawRelation::Shared(0, end)],
            )
        });
        self.edit("drag a point", |d| d.sketch_move_point(sk, end, [11., 12.]));
        let label = self.edit("dimension an arc", |d| {
            d.sketch_constrain(sk, Constraint::Radius(path[1], 8.))
        });
        self.edit("delete a dimension", |d| {
            d.sketch_remove_entities(sk, &[], &[], &[label])
        });
        let axis = self.edit("draw a centreline", |d| {
            d.sketch_add_curve_with(
                sk,
                LooseCurve::Line {
                    a: At([5., 20.]),
                    b: At([5., 30.]),
                },
                &[DrawRelation::Vertical(0)],
            )
        });
        let k = self.edit("dimension a line", |d| {
            d.sketch_constrain(sk, Constraint::Length(axis, 10.))
        });
        self.edit("edit a dimension", |d| d.sketch_set_dimension(sk, k, 12.));
        let p = self.curve(sk, axis).ends().unwrap().0;
        let fix = self.edit("fix a point", |d| {
            d.sketch_constrain(sk, Constraint::Fix(p))
        });
        self.edit("remove a relation", |d| {
            assert!(d.sketch_unconstrain(sk, fix));
            Ok(())
        });
        let construction = self.edit("draw construction geometry", |d| {
            d.sketch_add_curve(
                sk,
                LooseCurve::Circle {
                    center: At([20., 10.]),
                    radius: 3.,
                },
            )
        });
        self.edit("delete construction geometry", |d| {
            d.sketch_remove_curve(sk, construction)
        });
        let rect = self.edit("draw a rectangle", |d| {
            d.try_sketch_add(
                sk,
                Outline::Rect {
                    center: [50., 30.],
                    size: [12., 8.],
                },
            )
        });
        self.edit("retype an outline", |d| {
            d.try_sketch_set(
                sk,
                rect,
                Outline::Rect {
                    center: [50., 30.],
                    size: [13., 11.],
                },
            )
        });
        let edges = self.outline(sk, rect);
        let corners: Vec<_> = edges
            .iter()
            .map(|id| self.curve(sk, *id).ends().unwrap().0)
            .collect();
        self.edit("fillet one sketch corner", |d| {
            d.sketch_fillet(sk, corners[0], 1.)
        });
        self.edit("fillet several sketch corners", |d| {
            d.sketch_fillet_corners(sk, &corners[1..], 1.)
        });
        let slot = self.edit("draw a slot", |d| {
            d.sketch_slot(sk, [60., 0.], [80., 0.], 6.)
        });
        self.edit("delete an outline", |d| d.try_sketch_remove(sk, slot));
    }

    fn copies(&mut self, sk: u64) {
        let origin = self.edit("materialize the sketch origin", |d| {
            d.sketch_datum(sk, SketchDatum::Origin)
        });
        let axis = self.edit("materialize a sketch axis", |d| {
            d.sketch_datum(sk, SketchDatum::VerticalAxis)
        });
        self.edit("draw a centre rectangle on the origin", |d| {
            d.sketch_centre_rectangle(sk, [0., 0.], [8., 6.], Some(origin), true, &[])
        });
        let oid = self.edit("draw a circle", |d| {
            d.sketch_add_with(
                sk,
                Outline::Circle {
                    center: [12., 6.],
                    radius: 2.,
                },
                &[],
            )
        });
        let seed = self.outline(sk, oid)[0];
        self.edit("mirror about a sketch axis", |d| {
            d.sketch_mirror(sk, &[seed], axis)
        });
        self.edit("pattern a row", |d| {
            d.sketch_row(sk, &[seed], 3, 7., SketchRowDirection::Y)
        });
        self.edit("pattern a ring about the origin", |d| {
            d.sketch_ring(sk, &[seed], 5, origin)
        });
        self.edit("offset an outline", |d| d.sketch_offset(sk, &[seed], 1.));
        self.edit("dimension a circle", |d| {
            d.sketch_constrain(sk, Constraint::Diameter(seed, 4.))
        });
    }

    fn palette_relations(&mut self, sk: u64) {
        use Constraint::*;
        let mut line = |a, b| {
            self.edit("draw a sketch line", |d| {
                d.sketch_add_path(sk, a, &[Segment::Line { to: b }], &[])
            })[0]
        };
        let base = line([0., 0.], [8., 0.]);
        let side = line([8., 0.], [8., 8.]);
        let top = line([0., 8.], [8., 8.]);
        let (a, b) = self.curve(sk, base).ends().unwrap();
        let corner = self.curve(sk, side).ends().unwrap().0;
        let oid = self.edit("draw a tangent circle", |d| {
            d.try_sketch_add(
                sk,
                Outline::Circle {
                    center: [4., 0.],
                    radius: 8.,
                },
            )
        });
        let circle = self.outline(sk, oid)[0];
        let mid = self.curve(sk, circle).center().unwrap();
        // Check each palette entry on its own, starting the next one on the reopened drawing.
        for (name, relation) in [
            ("horizontal", Horizontal(base)),
            ("vertical", Vertical(side)),
            ("parallel", Parallel(base, top)),
            ("perpendicular", Perpendicular(base, side)),
            ("tangent", Tangent(circle, top)),
            ("equal", Equal(base, side)),
            ("coincident points", Coincident(b, corner)),
            ("point on curve", PointOn(mid, base)),
            ("midpoint", Midpoint(mid, base)),
            ("point distance", Distance(a, b, 8.)),
            ("distance to line", DistanceToLine(mid, top, 8.)),
            ("angle", Angle(base, side, 90.)),
        ] {
            let k = self.edit(name, |d| d.sketch_constrain(sk, relation));
            self.edit("remove the relation", |d| {
                assert!(d.sketch_unconstrain(sk, k));
                Ok(())
            });
        }
    }

    fn trim_rounds(&mut self, sk: u64) {
        let outline = self.edit("draw the circle to trim", |d| {
            d.try_sketch_add(
                sk,
                Outline::Circle {
                    center: [80., 70.],
                    radius: 10.,
                },
            )
        });
        let circle = self.outline(sk, outline)[0];
        self.edit("draw the first cutter", |d| {
            d.sketch_add_path(sk, [65., 70.], &[Segment::Line { to: [95., 70.] }], &[])
        });
        self.edit("trim a circle into an arc", |d| {
            d.sketch_trim(sk, circle, [80., 60.])
        });
        self.edit("draw the second cutter", |d| {
            d.sketch_add_path(sk, [80., 65.], &[Segment::Line { to: [80., 85.] }], &[])
        });
        self.edit("trim an arc", |d| d.sketch_trim(sk, circle, [87., 77.]));
    }

    fn snapped_corner(&mut self, sk: u64, edge: &solid_engine::ProjectedEdge) {
        let source = self.edit("convert a construction edge", |d| {
            d.convert_edges(sk, std::slice::from_ref(edge), true)
        })[0];
        let support = self.curve(sk, source);
        let corner = support.ends().unwrap().0;
        let (_, [x, y]) = sketch_data(&self.doc, sk)
            .points
            .iter()
            .find(|r| r.0 == corner)
            .copied()
            .unwrap();
        let rect = self.edit("draw a rectangle sharing a support corner", |d| {
            d.sketch_add_with(
                sk,
                Outline::Rect {
                    center: [x + 5., y + 4.],
                    size: [10., 8.],
                },
                &[DrawRelation::Shared(0, corner)],
            )
        });
        self.edit("fillet two drawn sides at a shared support corner", |d| {
            d.sketch_fillet(sk, corner, 1.)
        });
        assert_eq!(self.curve(sk, source), support);
        self.edit("delete the filleted outline at the support corner", |d| {
            d.try_sketch_remove(sk, rect)
        });
        assert_eq!(self.curve(sk, source), support);
    }

    fn on_face(&mut self, sk: u64, edges: &[solid_engine::ProjectedEdge]) {
        let at = |y| {
            edges
                .iter()
                .find(|e| {
                    e.boundary
                        && matches!(e.curve,Some(ProjectedCurve::Line{a,b}) if a[1]==y && b[1]==y)
                })
                .unwrap()
        };
        let edge = self.edit("convert a named edge", |d| {
            d.convert_edges(sk, std::slice::from_ref(at(30.)), false)
        })[0];
        let cut = self.edit("draw across a converted edge", |d| {
            d.sketch_add_path(sk, [-24., 15.], &[Segment::Line { to: [-24., 45.] }], &[])
        })[0];
        self.edit("trim against the part", |d| {
            let pose = d.sketch_geometry(sk).unwrap();
            d.edit_on_part(sk, Some(&pose), |c| c.sketch_trim(sk, cut, [-24., 40.]))
        });
        let end = self.curve(sk, cut).ends().unwrap().1;
        let relation = sketch_data(&self.doc, sk).part_links(Some(end), None)[0]
            .1
            .unwrap();
        self.edit("replace a part reference", |d| {
            d.replace_part_edge(sk, edge, &[], at(-30.), None, edges)
        });
        self.edit("release a point snap", |d| {
            d.release_part_links(sk, edge, &[relation])
        });
        self.edit("release a converted edge", |d| {
            d.release_part_edge(sk, edge)
        });
    }
}

#[test]
fn every_kind_of_sketch_edit_saves_and_reopens() {
    let (doc, _, sk, _, edges) = attached_box();
    let path = std::env::temp_dir().join(format!(
        "solid-all-sketch-edits-{}.solid",
        std::process::id()
    ));
    let mut file = EditFile { doc, path };
    file.doc = file.reopen("attach a sketch to a named face");
    file.on_face(sk, &edges);
    file.snapped_corner(sk, edges.iter().find(|edge| edge.boundary).unwrap());
    let drawing = file.edit("create a sketch", |d| Ok(d.add_sketch(Plane::Xy)));
    file.drawing(drawing);
    let tools = file.edit("create a placed sketch", |d| {
        Ok(d.add_sketch_placed(Plane::Xz, [3., 2., 1.], [0.; 3])
            .unwrap())
    });
    file.copies(tools);
    let relations = file.edit(
        "create the relation sketch",
        |d| Ok(d.add_sketch(Plane::Xy)),
    );
    file.palette_relations(relations);
    file.trim_rounds(relations);

    // Undo keeps the high-water IDs from the slot. Its authored items return exactly.
    let baseline = file.doc.items().to_vec();
    file.doc
        .sketch_slot(relations, [35., 35.], [45., 35.], 2.)
        .unwrap();
    let with_slot = file.reopen("draw a slot before undo").to_json();
    assert!(file.doc.undo());
    assert_eq!(file.reopen("undo a sketch edit").items(), baseline);
    assert!(file.doc.redo());
    assert_eq!(file.reopen("redo a sketch edit").to_json(), with_slot);
}
