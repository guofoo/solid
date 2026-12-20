from pathlib import Path
import os
p=Path('crates/model/tests/copykept.rs')
s=p.read_text().replace('//! The file keeps the picked words. Live descriptions can still name an absent\n//! owner, but a copy belongs only to a repeat still in the document (N-532).','''//! The file keeps the picked words (N-532). Only a marked pick names
//! a removed repeat in its live description (N-554).''')
at=s.index('#[test]\nfn a_repeat_leaving')
a,b=s[:at],s[at:]
s=a+'''// Retain every earlier unmarked case. Sketch and Plane now capture a
// mark on these faces, so exercise both forms with the same saved words.
fn holder_cases() -> impl Iterator<Item = (Holder, bool)> {
    Holder::ALL.iter().map(|&h| (h, false))
        .chain([(Holder::Sketch, true), (Holder::Plane, true)])
}

fn removal_case(repeat: Repeat, holder: Holder, saved: Saved, marked: bool) -> (Document, ItemId, ItemId) {
    let (mut doc, row, id) = made(repeat, holder, saved);
    if matches!(holder, Holder::Sketch | Holder::Plane) {
        let mut names = doc.item(id).unwrap().pick_names.clone();
        let pick = names[0].as_mut().unwrap();
        assert_eq!(pick.fixed_to, [row]);
        if !marked {
            pick.fixed_to.clear();
            doc.set_pick_names(id, names);
        }
    }
    (doc, row, id)
}

fn after_removal(holder: Holder, way: Way, marked: bool, label: &str) -> String {
    let words = removed_words(holder, way);
    if marked { format!("{words}, a copy of {label} (removed)") } else { words }
}

'''+b.replace('for &holder in Holder::ALL {','for (holder, marked) in holder_cases() {').replace('saved {saved:?}", way.command()', 'saved {saved:?}, marked {marked}", way.command()').replace('{holder:?}, {saved:?}", way.command()', '{holder:?}, {saved:?}, marked {marked}", way.command()').replace('= made(repeat, holder, saved);','= removal_case(repeat, holder, saved, marked);').replace('= made(Repeat::Grid, holder, saved);','= removal_case(Repeat::Grid, holder, saved, marked);').replace('let gone = removed_words(holder, way);','let gone = after_removal(holder, way, marked, label);',1).replace('let gone = removed_words(holder, way);','let gone = after_removal(holder, way, marked, "Stops");').replace('All nine go with the plan.', 'All eleven cases go with the plan.').replace('(7 + 9) * 2 * 3','(7 + 11) * 2 * 3').replace('Way::ALL.len() * Holder::ALL.len()', 'Way::ALL.len() * 11').replace('(3 * 9 + 2) * 3 * 6','(3 * 11 + 4) * 3 * 6')
(Path(os.environ['S'])/'copykept.rs').write_text(s)
