use super::*;

#[test]
fn replacing_one_or_all_part_links_refreshes_the_entire_inspection_and_undo_restores_it() {
    for chosen_only in [true, false] {
        let (mut d, _, sk, _, edges) = attached_box();
        let edge_at = |x| {
            edges
                .iter()
                .find(|e| {
                    e.boundary
                        && matches!(e.curve,
            Some(ProjectedCurve::Line{a,b}) if a[0] == x && b[0] == x)
                })
                .unwrap()
        };
        let source = d
            .convert_edges(sk, std::slice::from_ref(edge_at(40.)), true)
            .unwrap()[0];
        let mut labels = vec![];
        for (x, y) in [(12., 3.), (20., -10.)] {
            let oid = d
                .try_sketch_add(
                    sk,
                    Outline::Circle {
                        center: [x, y],
                        radius: 3.,
                    },
                )
                .unwrap();
            let s = sketch_data(&d, sk);
            let id = s.outlines.iter().find(|r| r.0 == oid).unwrap().1[0];
            let p = s
                .curves
                .iter()
                .find(|r| r.0 == id)
                .unwrap()
                .1
                .center()
                .unwrap();
            labels.push(
                d.sketch_constrain(sk, Constraint::DistanceToLine(p, source, 40. - x))
                    .unwrap(),
            );
        }
        let snapshot = d.build_snapshot();
        let old = d.sketch_state(sk).unwrap().clone();
        assert!(std::ptr::eq(
            d.sketch_state(sk).unwrap(),
            snapshot.sketch_state(sk).unwrap()
        ));
        let selected = if chosen_only { &labels[..1] } else { &[] };
        d.replace_part_edge(sk, source, selected, edge_at(-40.), None, &edges)
            .unwrap();
        let reopened = Document::from_json(&d.to_json()).unwrap();
        let fresh = reopened.sketch_state(sk).unwrap();
        assert_ne!(fresh, &old);
        assert_eq!(d.sketch_state(sk).unwrap(), fresh);
        assert_eq!(snapshot.sketch_state(sk).unwrap(), &old);
        assert!(d.undo());
        assert_eq!(d.sketch_state(sk).unwrap(), &old);
        assert!(d.redo());
        assert_eq!(d.sketch_state(sk).unwrap(), fresh);
        d.release_part_edge(sk, source).unwrap();
        let opened = Document::from_json(&d.to_json()).unwrap();
        assert_eq!(d.sketch_state(sk), opened.sketch_state(sk));
    }
}
