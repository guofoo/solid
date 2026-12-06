use super::*;
use solid_engine::Segment;
use solid_model::{SketchDatum, SketchRowDirection};

#[test]
fn editing_the_displayed_pose_keeps_each_tool_name_for_undo_and_redo() {
    for name in [
        "Trim",
        "Sketch Mirror",
        "Sketch Row",
        "Sketch Ring",
        "Sketch Offset",
        "Diameter",
        "Centre Rectangle",
    ] {
        let (mut d, _, sk, mut engine, edges) = attached_box();
        let guide = d
            .convert_edges(
                sk,
                std::slice::from_ref(edges.iter().find(|e| e.boundary).unwrap()),
                true,
            )
            .unwrap()[0];
        let seed = d
            .try_sketch_add(
                sk,
                Outline::Circle {
                    center: [8., 7.],
                    radius: 2.,
                },
            )
            .unwrap();
        let seed = sketch_data(&d, sk)
            .outlines
            .iter()
            .find(|r| r.0 == seed)
            .unwrap()
            .1[0];
        let cut = d
            .sketch_add_path(sk, [0., 0.], &[Segment::Line { to: [10., 0.] }], &[])
            .unwrap()[0];
        d.sketch_add_path(sk, [5., -2.], &[Segment::Line { to: [5., 3.] }], &[])
            .unwrap();
        let eval = engine.build(&d.sketch_plane_query(sk).unwrap()).unwrap();
        let pose = eval.sketch_geometry.as_deref().unwrap();
        let before = d.items().to_vec();
        d.begin_group();
        d.edit_on_part(sk, Some(pose), |candidate| {
            match name {
                "Trim" => {
                    candidate.trim_checked(sk, cut, [8., 0.])?;
                }
                "Sketch Mirror" => {
                    candidate.sketch_mirror(sk, &[seed], guide)?;
                }
                "Sketch Row" => {
                    candidate.sketch_row(sk, &[seed], 3, 7., SketchRowDirection::X)?;
                }
                "Sketch Ring" => {
                    let p = candidate.sketch_datum(sk, SketchDatum::Origin)?;
                    candidate.sketch_ring(sk, &[seed], 5, p)?;
                }
                "Sketch Offset" => {
                    candidate.sketch_offset(sk, &[seed], 2.)?;
                }
                "Diameter" => {
                    candidate.sketch_constrain(sk, Constraint::Diameter(seed, 4.))?;
                }
                "Centre Rectangle" => {
                    candidate.sketch_centre_rectangle(
                        sk,
                        [25., 0.],
                        [8., 12.],
                        None,
                        false,
                        &[],
                    )?;
                }
                _ => unreachable!(),
            }
            Ok(())
        })
        .unwrap();
        d.end_group();
        assert_eq!(d.undo_description().as_deref(), Some(name));
        let after = d.items().to_vec();
        assert!(d.undo());
        assert_eq!(d.items(), before);
        assert_eq!(d.redo_description().as_deref(), Some(name));
        assert!(d.redo());
        assert_eq!(d.items(), after);
    }
}

#[test]
fn a_refused_or_empty_candidate_preserves_the_previous_step_and_redo() {
    let (mut d, _, sk, _, _) = attached_box();
    d.sketch_centre_rectangle(sk, [1., 2.], [8., 7.], None, false, &[])
        .unwrap();
    let before = d.items().to_vec();
    let name = d.undo_description();
    let failed = d.edit_on_part(sk, None, |c| {
        c.sketch_datum(sk, SketchDatum::Origin)?;
        c.trim_checked(sk, 999, [0., 0.])
    });
    assert!(failed.is_err());
    assert_eq!(d.items(), before);
    assert_eq!(d.undo_description(), name);
    assert!(d.undo());
    let revision = d.revision();
    d.edit_on_part(sk, None, |c| {
        let ring = c.try_sketch_add(
            sk,
            Outline::Circle {
                center: [3., 5.],
                radius: 2.,
            },
        )?;
        assert!(c.sketch_remove(sk, ring));
        Ok(())
    })
    .unwrap();
    assert_eq!(d.revision(), revision);
    assert_eq!(d.redo_description(), name);
}
