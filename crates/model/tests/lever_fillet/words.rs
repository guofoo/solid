//! A refusal shows the kernel facade's sentence, never the kernel's engineering status
//! (review U's replay, finding 1: "... (Fillet Corner Error: Corner Edge Computation
//! Failure)."). Real documents, a Fillet and a Chamfer on each: the reviewer's hair
//! file (the designer's lever with the boss 1e-8 mm across the web) and a boss on a
//! sloping face and on a round face, each 3 mm where the face beside it is narrower.
//! The facade's other kinds, with every status the executive appends, are held in the
//! engine (`finish_refusal::tests`).
use super::*;
use solid_model::{CombineMode, Shape, ShapeKind};

const HAIR: &str = include_str!("hair-across-1e-8.solid");

fn shows_a_status(s: &str) -> bool {
    let words: Vec<&str> = s.split_whitespace().collect();
    s.contains("Error:")
        || s.contains("::")
        || words
            .windows(2)
            .any(|w| w[0] == "status" && w[1].chars().next().is_some_and(|c| c.is_ascii_digit()))
        || words.iter().any(|w| w.contains('_'))
}

fn primitive(d: &mut Document, kind: ShapeKind, shape: Shape, at: P3, rotation: P3) -> u64 {
    let id = d.add(kind);
    d.set_shape(id, shape);
    d.set_position(id, at);
    d.set_rotation(id, rotation);
    id
}

/// The stock, and the point of the boss's foot to pick.
fn documents() -> Vec<(&'static str, Document, u64, Vec<P3>)> {
    let hair = Document::from_json(HAIR).unwrap();
    let Kind::Fillet { source, edges, .. } = &hair.item(14).unwrap().kind else {
        panic!("the hair file's Fillet 1")
    };
    let (source, edges) = (*source, edges.clone());
    let mut cells = vec![("the hair file", hair, source, edges)];

    let mut d = Document::new();
    let plate = primitive(&mut d, ShapeKind::Box, Shape::Box { width: 60., height: 10., depth: 60. }, [0.; 3], [0., 0., 10.]);
    let boss = primitive(&mut d, ShapeKind::Cylinder, Shape::Cylinder { radius: 5., height: 7. }, [0., 3.5, 0.], [0.; 3]);
    let u = d.combine(CombineMode::Union, &[plate, boss]).unwrap();
    let y = (5. + 5. * 10f64.to_radians().sin()) / 10f64.to_radians().cos();
    cells.push(("a boss on a sloping face", d, u, vec![[5., y, 0.]]));

    let mut d = Document::new();
    let bar = primitive(&mut d, ShapeKind::Cylinder, Shape::Cylinder { radius: 20., height: 60. }, [0.; 3], [0., 0., 90.]);
    let boss = primitive(&mut d, ShapeKind::Cylinder, Shape::Cylinder { radius: 5., height: 6. }, [0., 18., 0.], [0.; 3]);
    let u = d.combine(CombineMode::Union, &[bar, boss]).unwrap();
    cells.push(("a boss on a round face", d, u, vec![[5., 20., 0.]]));
    cells
}

#[test]
fn a_refusal_on_a_real_part_shows_no_kernel_status() {
    let mut wrong = Vec::new();
    let mut refused = 0;
    let mut display = DisplayBuild::new();
    for (name, doc, stock, edges) in documents() {
        // The hair file's small boss drops out at this size (review U's replay, finding 3:
        // "Sketch 3: Extrude 1 edge (Arc 2 / top) is gone"); the window passes Union 2's
        // and Hole 2's stock on, and so does this recipe.
        let omitted = if name == "the hair file" { [8, 10].into() } else { Default::default() };
        let input = Box::new(doc.history_recipe(stock, true, &omitted).unwrap());
        for (tool, solid) in [
            ("fillet", Solid::Fillet { solid: input.clone(), radius: 3., edges: edges.clone() }),
            ("chamfer", Solid::Chamfer { solid: input.clone(), size: 3., edges: edges.clone() }),
        ] {
            match display.body(stock, solid) {
                Ok(m) => eprintln!("{name}, 3 mm {tool}: built, exact={} volume={:.6}", m.exact, m.volume),
                Err(e) => {
                    refused += 1;
                    eprintln!("{name}, 3 mm {tool}: {e}");
                    let own = !e.contains("does not fit: a face beside")
                        || e.ends_with("(a smaller size, or more material beside the edge).");
                    if shows_a_status(&e) || !own {
                        wrong.push(format!("{name}, 3 mm {tool}: {e}"));
                    }
                }
            }
        }
    }
    // The three fillets are refused (review U's replay); a chamfer may build.
    assert!(refused >= 3, "{refused} refused");
    assert!(wrong.is_empty(), "{} of {refused} refusals:\n{}", wrong.len(), wrong.join("\n"));
}
