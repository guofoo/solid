//! Side Chamfer after bottom Fillet, with and without a through-hole.
use super::whole_run::{assert_measures, assert_run_cut, flat_pair_trio_whole_run_hand};
use solid_engine::{FacePick, MeshEngine, Outline, Plane};
use solid_model::{Document, ItemId};

fn part(k: f64, saved: bool, middle: bool, drilled: bool) -> (Document, ItemId) {
    if saved {
        let input=include_str!("../../../../docs/notes/2026-12-15/review-bq-evidence/parts/m-rect-top-together.solid.unchecked");
        return (
            Document::from_json(input).unwrap(),
            if drilled { 7 } else { 6 },
        );
    }
    let mut d = Document::new();
    let mut sections = vec![];
    for (y, r) in [(0., 8.), (20., 11.5), (40., 15.)] {
        if !middle && y == 20. {
            continue;
        }
        let i = d
            .add_sketch_placed(Plane::Xz, [0., y * k, 0.], [0.; 3])
            .unwrap();
        d.sketch_add(
            i,
            Outline::Rect {
                center: [0.; 2],
                size: [r * 2. * k, r * k],
            },
        )
        .unwrap();
        sections.push(i);
    }
    let stock = d.loft(&sections).unwrap();
    let round = d.fillet(stock, 2. * k, vec![[0., 0., 4. * k]]).unwrap();
    let bevel = d
        .chamfer(round, k, vec![[11.5 * k, 20. * k, 5.75 * k]])
        .unwrap();
    let id = if drilled {
        d.hole(
            bevel,
            5. * k,
            None,
            FacePick {
                point: [0., 40. * k, 0.],
                normal: [0., 1., 0.],
            },
        )
        .unwrap()
    } else {
        bevel
    };
    (d, id)
}

#[test]
fn pair_and_trio_cut_the_whole_run_on_both_routes() {
    for (saved, k) in [(false, 1.), (false, 2.), (true, 1.)] {
        for drilled in [false, true] {
            let hole = drilled.then_some(if saved { [3., 3.] } else { [0., 0.] });
            let hand = flat_pair_trio_whole_run_hand(hole, k);
            for plain in [true, false] {
                let name = format!("saved={saved} k={k} drilled={drilled} plain={plain}");
                let (d, id) = part(k, saved, plain, drilled);
                let mut engine = if plain {
                    MeshEngine::mesh_only()
                } else {
                    MeshEngine::new()
                };
                let m = engine
                    .build_within(&d.tagged_solid_of(id).unwrap(), super::FINAL)
                    .unwrap();
                assert!(!m.exact, "{name}");
                assert_run_cut(&name, &m, k);
                assert_measures(&name, &m, d.sketch_miss(id), hand);
            }
        }
    }
}
