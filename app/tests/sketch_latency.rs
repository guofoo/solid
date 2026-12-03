//! Run on a release build with the Makepad remote client beside the app.
#[path = "../../crates/model/tests/support/temp_place.rs"]
mod temp_place;
use solid_engine::{Constraint, Outline, Plane};
use solid_model::{Document, Kind, LooseCurve, SketchPoint::At, SketchRowDirection};
use std::{fs, process::Command};

fn tool_sketch() -> Document {
    let mut d = Document::new();
    let id = d.add_sketch(Plane::Xy);
    let curves = |d: &Document, outline| {
        let Kind::Sketch(s) = &d.item(id).unwrap().kind else {
            unreachable!()
        };
        s.outlines
            .iter()
            .find(|(n, _)| *n == outline)
            .unwrap()
            .1
            .clone()
    };
    let seed = d
        .sketch_add(
            id,
            Outline::Circle {
                center: [20., 20.],
                radius: 5.,
            },
        )
        .unwrap();
    let seed = curves(&d, seed)[0];
    d.sketch_constrain(id, Constraint::Diameter(seed, 10.))
        .unwrap();
    let mut axes = Vec::new();
    for b in [[0., 45.], [45., 0.]] {
        let axis = d
            .sketch_add_curve(
                id,
                LooseCurve::Line {
                    a: At([0.; 2]),
                    b: At(b),
                },
            )
            .unwrap();
        let (a, b) = d
            .sketch_geometry(id)
            .unwrap()
            .curves
            .iter()
            .find(|(k, _)| *k == axis)
            .unwrap()
            .1
            .ends()
            .unwrap();
        d.sketch_constrain_many(id, &[Constraint::Fix(a), Constraint::Fix(b)])
            .unwrap();
        axes.push(axis);
    }
    let mirrored = d.sketch_mirror(id, &[seed], axes[0]).unwrap();
    d.sketch_mirror(id, &[seed, mirrored[0]], axes[1]).unwrap();
    let groove = d
        .sketch_add(
            id,
            Outline::Circle {
                center: [51., 0.],
                radius: 7.,
            },
        )
        .unwrap();
    d.sketch_offset(id, &curves(&d, groove), 2.).unwrap();
    let vent = d.sketch_slot(id, [-49., -44.], [-39., -44.], 4.).unwrap();
    d.sketch_row(id, &curves(&d, vent), 12, 8., SketchRowDirection::Y)
        .unwrap();
    d.sketch_centre_rectangle(id, [0.; 2], [130., 110.], None, true, &[])
        .unwrap();
    assert_eq!(d.sketch_geometry(id).unwrap().curves.len(), 61);
    d
}

#[test]
#[ignore = "manual hidden-window release latency"]
fn time_sketch_dimension_and_drag() {
    let output = std::env::var_os("SOLID_SKETCH_BENCH_DIR");
    let place = crate::temp_place::TempPlace::new("sketch-latency");
    let dir = output
        .as_ref()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            place.to_path_buf()
        });
    fs::create_dir_all(&dir).unwrap();
    tool_sketch().save(&dir.join("61-tools.solid")).unwrap();
    let result = Command::new("python3")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/sketch_latency/window.py"
        ))
        .arg(env!("CARGO_BIN_EXE_solid"))
        .arg(&dir)
        .env("SOLID_LOCK_DIR", dir.join(format!("leases-{}", std::process::id())))
        .env_remove("SOLID_DATA_DIR")
        .status()
        .unwrap();
    assert!(result.success(), "trace in {}", dir.display());
    if output.is_none() {
        fs::remove_dir_all(dir).unwrap();
    }
}
