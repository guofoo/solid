use super::*;
use crate::tree_menu::Target;

mod fixture;
pub(super) use self::fixture::{setup, From};

mod walk;
use walk::{intersections, walk, Choice};

pub(super) fn questions() -> impl Iterator<Item = Tool> {
    TOOLS.into_iter().filter(|&tool| stages(tool).contains(&Stage::FirstPick)
        && stages(tool).contains(&Stage::Question))
}

#[test]
fn every_row_and_face_menu_command_runs_on_its_menu_target_after_leaving_each_tool() {
    let mut failures = Vec::new();
    let mut cells = 0;
    let questions = questions().map(From::Question);
    for from in TOOLS.map(From::Tool).into_iter().chain(questions).chain([From::End]) {
        let (mut cx, mut menu, targets) = setup(from, false);
        let hits = intersections(&menu);
        let alternatives = menu.other_list(&mut cx, &hits);
        let mut seen = std::collections::HashSet::new();
        for (index, target) in targets.into_iter().enumerate() {
            let kind = match target { Target::Row(_, h) => if h { "heading" } else { "row" }, Target::Part(p) =>
                if matches!(p.part, Part::Face(_)) { "face" } else { "edge" }, Target::ViewBody(_) => "body", Target::Space => "space", _ => unreachable!() };
            for label in menu.menu_labels(target).into_iter().filter(|&label| seen.insert((kind, label))) {
                let actions = if label == "Select Other" {
                    std::iter::once((label, Choice::List)).chain(alternatives.iter().enumerate().map(|(i,l)|
                        (l.as_str(), Choice::Alternative(i)))).collect()
                } else if let Some(view) = menu.view_menu_command(target, label) { vec![(label, Choice::View(label, view))] }
                else { vec![(label, Choice::Command(label))] };
                for (name, choice) in actions {
                    for next in [KeyCode::ReturnKey, KeyCode::Escape, KeyCode::Delete] {
                        cells += 1;
                        let actual = walk(from, index, choice, next, true);
                        let expected = walk(from, index, choice, next, false);
                        let reason = match (&actual, &expected) {
                            (Ok(a), Ok(b)) if a == b => continue,
                            (Ok(a), Ok(b)) => format!("before {:?}/{:?}, after {:?}/{:?}, saved matches {}/{}",
                                a.0.status,b.0.status,a.1.status,b.1.status,a.0.bytes == b.0.bytes,a.1.bytes == b.1.bytes),
                            (Err(e), _) | (_, Err(e)) => e.clone(),
                        };
                        let failure = format!("{from:?}/{kind}/{name}/{next:?}: {reason}");
                        if failures.len() < 5 { eprintln!("{failure}"); }
                        failures.push(failure);
                    }
                }
            }
        }
    }
    eprintln!("menu table: {cells} cells");
    assert!(failures.is_empty(), "{} failures in {cells} cells:\n{}", failures.len(), failures.join("\n"));
}
