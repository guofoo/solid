//! Review L: a body built from triangles is written "about" only to digits its bound vouches
//! for, and the bound is measured to hold the truth. A box with every edge filleted read
//! "about 25000" for 23,701.69: the estimate of what the facets fall short of the round faces
//! took the flat faces beside the fillets for round ones and added 855 that are not there; a box
//! with one edge filleted 5 was then held to 0.43 where its facets fall 0.89 short. The table
//! (`common/facet_cases.rs`): every body against its closed form, at three sizes; each cell
//! holds the truth inside its bound, is written true to its last digit, and is written no more
//! than two places coarser than the body bears: than its value misses by, or its triangles
//! alone where they miss by less.
use solid_engine::*;

#[path = "common/facet_cases.rs"]
mod facet_cases;


#[test]
fn every_body_of_triangles_is_written_to_digits_its_bound_holds() {
    check(facet_cases::every());
}

/// Review K of digits4: a ball shelled 0.3 was written "about 380" for 365.794: a Shell's
/// cavity is the facets outside it moved in, not chords of a surface of its own.
#[test]
fn every_hollow_body_of_triangles_is_written_to_digits_its_bound_holds() {
    check(facet_cases::hollow());
}

#[test]
fn the_six_former_thin_walls_are_refused_before_measuring() {
    let mut count = 0;
    for (what, mut solid, _) in facet_cases::hollow_at_size(0.1) {
        let Solid::Shell { thickness, .. } = &mut solid else { continue };
        if *thickness != 0.05 { continue }
        *thickness = 0.03;
        for mut engine in [MeshEngine::new(), MeshEngine::mesh_only()] {
            let error = engine.build(&solid).unwrap_err();
            assert_eq!(error.message,
                "A Shell wall must be 0.05 to 100000 mm. This wall is 0.03 mm.", "{what}");
        }
        count += 1;
    }
    assert_eq!(count, 6);
}

fn check(cases: Vec<(String, Solid, f64)>) {
    let mut failed = Vec::new();
    let (mut cells, mut tightest, mut coarsest) = (0, (f64::INFINITY, String::new()), (0f64, String::new()));
    for (what, solid, truth) in cases {
        let mesh = match MeshEngine::mesh_only().build(&solid) {
            Ok(mesh) => mesh,
            Err(e) => { failed.push(format!("{what}: {}", e.message)); continue; }
        };
        cells += 1;
        let volume = mesh.shown_volume(0.);
        let written = volume.shown();
        let step = shown_step(volume.error);
        let off = (volume.value - truth).abs();
        // How much of the bound the value's miss leaves, and how many places coarser it is
        // written than the body bears: than the miss of its value, or of its triangles alone
        // where that is less (a bound that only widens cannot buy its own coarseness).
        let margin = 1. - off / volume.error;
        let bears = off.min((mesh.volume - truth).abs()).max(1e-9);
        let coarser = (step / shown_step(bears)).log10().round();
        println!("FACETS {what}: truth {truth:.4}; the triangles {:.4}; value {:.4} +- {:.4}; written about {written}; margin {margin:.2}; {coarser} places coarser", mesh.volume, volume.value, volume.error);
        if margin < tightest.0 { tightest = (margin, what.clone()); }
        if coarser > coarsest.0 { coarsest = (coarser, what.clone()); }
        if !(off <= volume.error) { failed.push(format!("{what}: {:.4} +- {:.4} does not hold {truth:.4}", volume.value, volume.error)); }
        if !((written - truth).abs() <= step) { failed.push(format!("{what}: writes {written} for {truth:.4}")); }
        let fault = facet_cases::kept_fault(&what);
        // N-347. Keep checking the bound and coarseness even when no digit survives.
        assert_eq!(written == 0., matches!(fault, Some(facet_cases::KeptFault::Unavailable)),
            "{what}: rounded volume {written}, check KEPT_FAULTS");
        if let Some(facet_cases::KeptFault::Step(kept)) = fault {
            // Held as it is: written to the step it is written to now, and still coarser than the
            // rule allows. A finer step, or a cell the rule passes, fails: the mesh is good again.
            if step != kept || coarser <= 2. { failed.push(format!("{what}: a kept fault is written to {step} ({coarser} places coarser), not {kept} and more than 2; take it off KEPT_FAULTS")); }
        } else if coarser > 2. && !facet_cases::KNOWN_COARSE.contains(&what.as_str()) { failed.push(format!("{what}: written to {step} where it bears {bears:.4}")); }
    }
    println!("FACETS {cells} cells; the tightest {:.2} of its bound left ({}); the coarsest {} places ({})", tightest.0, tightest.1, coarsest.0, coarsest.1);
    assert!(failed.is_empty(), "{} of {cells} cells:\n{}", failed.len(), failed.join("\n"));
}
