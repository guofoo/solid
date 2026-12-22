//! Stage 1 Item 4 probe: check every body red at background priority through DisplayWorker's final answer.
use solid_engine::{exact_cost, DisplayWorker, Engine, Job, Mesh, MeshEngine, Outline, Plane, Profile, Segment, Solid};
use solid_model::{Document, ItemId};
use std::path::Path;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

fn hang() -> Duration {
    let text = include_str!("../../../tools/gate/hang-seconds");
    Duration::from_secs(text.trim().parse().unwrap())
}

fn open_part(name: &str) -> Document {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/gate/parts").join(name);
    Document::from_json(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn named(d: &Document, name: &str) -> ItemId {
    d.items().iter().find(|i| i.name == name).unwrap().id
}

fn display_final(id: u64, solid: Solid, label: &str) -> (Result<Arc<Mesh>, String>, usize) {
    let (send, wake) = mpsc::channel();
    let worker = DisplayWorker::new(move || { let _ = send.send(()); });
    worker.submit(Job { revision: 1, bodies: vec![(id, solid)] });
    let until = Instant::now() + hang();
    let mut retries = 0usize;
    loop {
        while worker.poll_retry().is_some() {
            retries += 1;
        }
        if let Some((built, last)) = worker.poll() {
            if !last { continue; }
            let (_, result) = built.bodies.into_iter().next().unwrap();
            return (result.map_err(|e| e.message), retries);
        }
        if let Some(failure) = worker.take_failure() {
            panic!("{label}: display worker stopped: {failure}");
        }
        wake.recv_timeout(until.saturating_duration_since(Instant::now()))
            .unwrap_or_else(|_| panic!("{label}: timed out waiting for DisplayWorker final answer"));
    }
}

#[test]
fn probe_item4_final_answers() {
    let mut cases: Vec<(&str, &str, u64, Solid)> = Vec::new();

    // 1. exact_profiles::the_testers_resized_pillow_blocks_are_exact_with_every_feature_after_them
    let v1 = open_part("pillow-v1.solid");
    let v1_ch = named(&v1, "Chamfer 1");
    cases.push(("exact_profiles::testers_resized", "pillow-v1 Chamfer 1", v1_ch, v1.tagged_solid_of(v1_ch).unwrap()));

    let wide = open_part("pillow-160-approx.solid");
    let wide_ch = named(&wide, "Chamfer 1");
    cases.push(("exact_profiles::testers_resized", "pillow-160 Chamfer 1", wide_ch, wide.tagged_solid_of(wide_ch).unwrap()));

    let tall = open_part("pillow-h60-approx.solid");
    let tall_ch = named(&tall, "Chamfer 1");
    cases.push(("exact_profiles::testers_resized", "pillow-h60 Chamfer 1", tall_ch, tall.tagged_solid_of(tall_ch).unwrap()));

    // 2. exact_profiles::the_pillow_block_base_resized_every_10_mm_centred_and_off_centre_stays_exact
    let sketch1 = named(&v1, "Sketch 1");
    let mut d110 = Document::from_json(&v1.to_json()).unwrap();
    d110.sketch_set_dimension(sketch1, 13, 110.).unwrap();
    d110.sketch_set_dimension(sketch1, 19, 55.).unwrap();
    cases.push(("exact_profiles::base_resized", "base 110 centred Chamfer 1", v1_ch, d110.tagged_solid_of(v1_ch).unwrap()));

    let mut d100 = Document::from_json(&v1.to_json()).unwrap();
    d100.sketch_set_dimension(sketch1, 13, 100.).unwrap();
    cases.push(("exact_profiles::base_resized", "base 100 off centre Chamfer 1", v1_ch, d100.tagged_solid_of(v1_ch).unwrap()));

    // 3. exact_profiles::the_pillow_block_boss_raised_from_45_to_80_stays_exact_and_survives_undo_and_redo
    let mut d160 = Document::from_json(&v1.to_json()).unwrap();
    d160.sketch_set_dimension(sketch1, 13, 160.).unwrap();
    d160.sketch_set_dimension(sketch1, 19, 80.).unwrap();
    cases.push(("exact_profiles::boss_raised", "base 160 centred Chamfer 1", v1_ch, d160.tagged_solid_of(v1_ch).unwrap()));

    // 4. exact_profiles::turned_profiles_that_touch_the_axis_are_exact_even_a_hair_off_it
    let ball180 = Solid::Revolve {
        profile: Profile { outlines: vec![Outline::Path { start: [0., -10.], segments: vec![Segment::Arc { through: [10., 0.], to: [0., 10.] }] }] },
        plane: Plane::Xy,
        angle: 180.,
    };
    cases.push(("exact_profiles::turned_profiles", "a ball 0 180", 1, ball180));

    // 5. round_part_dimensions::the_hub_keyway_holds_its_nearest_side_clearance_through_resize_save_and_undo
    let hub_src = include_str!("../../../docs/notes/2026-12-03/by-hand-6/hub.solid");
    let mut hub1 = Document::from_json(hub_src).unwrap();
    hub1.sketch_set_dimension(1, 14, 10.).unwrap();
    hub1.sketch_set_dimension(5, 12, 12.8).unwrap();
    assert!(hub1.sketch_unconstrain(5, 12));
    cases.push(("round_part_dimensions::hub_keyway", "hub resized sketch_plane_query(5)", 5, hub1.sketch_plane_query(5).unwrap()));
    cases.push(("round_part_dimensions::hub_keyway", "hub resized tagged_solid_of(7)", 7, hub1.tagged_solid_of(7).unwrap()));

    // 6. round_part_dimensions::an_older_version_cannot_read_the_new_relation
    let mut hub2 = Document::from_json(hub_src).unwrap();
    assert!(hub2.sketch_unconstrain(5, 12));
    cases.push(("round_part_dimensions::older_version", "hub original sketch_plane_query(5)", 5, hub2.sketch_plane_query(5).unwrap()));

    // First check MeshEngine::build reason for base 110 centred & base 100 off centre (line 97 didn't print reason)
    if std::env::var_os("PROBE_CHECK_LINE97").is_some() {
        for (lbl, solid) in [("base 110 centred", d110.tagged_solid_of(v1_ch).unwrap()), ("base 100 off centre", d100.tagged_solid_of(v1_ch).unwrap())] {
            let (res, cost) = exact_cost(|| MeshEngine::new().build(&solid));
            match res {
                Ok(m) => println!("LINE97\t{lbl}\tOk\texact={}\treason={:?}\tvol={:.6}\tcpu_s={:.3}", m.exact, m.approximation_reason(), m.volume, cost.cpu.as_secs_f64()),
                Err(e) => println!("LINE97\t{lbl}\tErr\t{}\tcpu_s={:.3}", e.message, cost.cpu.as_secs_f64()),
            }
        }
    }

    for (test_name, body_name, id, solid) in cases {
        let ((res, retries), cost) = exact_cost(|| display_final(id, solid, body_name));
        match res {
            Ok(m) => {
                println!(
                    "ITEM4\t{test_name}\t{body_name}\tOk\texact={}\treason={:?}\tvol={:.6}\tsketch_edges={}\tretries={retries}\tcpu_s={:.3}",
                    m.exact, m.approximation_reason(), m.volume, m.sketch_edges.len(), cost.cpu.as_secs_f64()
                );
            }
            Err(e) => {
                println!("ITEM4\t{test_name}\t{body_name}\tErr\texact=false\treason={e:?}\tvol=-\tsketch_edges=0\tretries={retries}\tcpu_s={:.3}", cost.cpu.as_secs_f64());
            }
        }
    }
}
