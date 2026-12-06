//! Two fixed things a sketch ties to one point within the tolerance are one place, at the
//! winner's numbers (N-119, ruling 2; review Z, finding 3): the origin, then a Fix (the lowest
//! relation id), then a held reference from the part (the lowest point id). Farther apart than the
//! tolerance it is the conflict it is on `main`, in `main`'s words (`fixed_places-main.tsv`,
//! written by a build of main at f0bb8662).
#[path = "support/fixed_places.rs"]
mod fixed_places;
use fixed_places::Fixed;
use solid_engine::{solve_sketch, Constraint, Curve, SketchGeometry, P2};
use std::collections::BTreeMap;

fn make(points: Vec<(u32, P2)>, curves: Vec<(u32, Curve)>, constraints: Vec<(u32, Constraint)>, origin: Option<u32>) -> SketchGeometry {
    SketchGeometry { origin, points, curves, constraints }
}

#[test]
fn two_fixed_things_tied_together_are_one_place_at_the_winners_numbers() {
    let main: BTreeMap<&str, &str> = include_str!("fixed_places-main.tsv").lines()
        .filter(|l| !l.starts_with('#')).map(|l| l.split_once('\t').unwrap()).collect();
    let mut failures = Vec::new();
    let (mut one, mut refused) = (0, 0);
    for (pair, apart, swap, name) in fixed_places::cells() {
        let (g, a, b) = fixed_places::cell(pair, apart, swap, make);
        let at = |id: u32| g.points.iter().find(|p| p.0 == id).unwrap().1;
        // The winner: the higher kind, or of one kind the lower id.
        let rank = |k: Fixed| match k { Fixed::Origin => 0, Fixed::Fix => 1, Fixed::Reference => 2 };
        let winner = if (rank(pair.0), a) <= (rank(pair.1), b) { a } else { b };
        let result = solve_sketch(&g, None);
        let words = fixed_places::answer(result.clone());
        if apart > solid_engine::SMALLEST_LENGTH {
            refused += 1;
            if Some(&words.as_str()) != main.get(name.as_str()) { failures.push(format!("{name}: {words} (main: {:?})", main.get(name.as_str()))); }
            continue;
        }
        one += 1;
        match result {
            Ok(solved) => {
                // The pose as it is stored: solved, then settled (N-119), which a solve that
                // stores nothing does not do (G1).
                let mut stored = g.clone();
                stored.apply_solution(&solved);
                stored.settle_to_store(&[]);
                let got = |id: u32| stored.points.iter().find(|p| p.0 == id).unwrap().1;
                if [a, b, 3].iter().any(|&p| got(p) != at(winner)) {
                    failures.push(format!("{name}: {:?} {:?} {:?}, the winner {winner} at {:?}", got(a), got(b), got(3), at(winner)));
                }
            }
            Err(e) => failures.push(format!("{name}: refused {}", e.message)),
        }
    }
    println!("{one} cells one place at the winner's numbers, {refused} refused as on main");
    assert!(failures.is_empty(), "{} cells:\n{}", failures.len(), failures.join("\n"));
}
