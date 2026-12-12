//! N-175 (4). Counts are on the tree. A combine or repeat can also have
//! a warning with no count, so read the row's panel as well. Never ask the
//! status for its classification or its list of notices.
use super::*;
use solid_model::{CombineMode, Kind, Plane3};

/// Take once, including the final drain after a gated round. Polling an empty
/// mailbox cannot change a build notice.
pub(in crate::refresh::tests) fn take(app: &mut App, cx: &mut Cx) {
    let before = combine::TAKES.get();
    app.take_built(cx);
    if combine::TAKES.get() != before {
        check(app, &app.ui.label(cx, ids!(status)).text());
    }
}

fn panel_warning(s: &State, id: ItemId, caption: &str) -> Option<String> {
    let item = s.doc.item(id)?;
    if let Some((cut, of)) = count_in(caption).filter(|(cut, of)| cut < of) {
        let words = s.combination_notice(id).unwrap_or_else(|| panic!("no panel count for {caption}"));
        assert!(words.starts_with(&format!("{cut} of {of} ")), "{caption}: {words}");
        return Some(words);
    }
    let words = s.combination_notice(id)?;
    if matches!(item.kind, Kind::Combine { .. }) {
        // Density is a property of the combination, never a build warning.
        return match s.combination_density_notice(id) {
            Some(density) => words.strip_prefix(&format!("{density}. ")).map(str::to_owned),
            None => Some(words),
        };
    }
    s.repeat_notice(id).map(|_| words)
}

pub(super) fn check(app: &App, status: &str) {
    let s = &app.s;
    let held = s.editor.is_some() || s.delete_question.is_some() || s.confirm_discard.is_some();
    let in_receipt = app.edit_status.as_ref().and_then(|edit| edit.holds.notice);
    let mut total = 0usize;
    let mut end = 0;
    for row in s.tree_rows().into_iter().filter(|r| !r.heading) {
        let item = s.doc.item(row.id).unwrap();
        if !matches!(item.kind, Kind::Combine { .. } | Kind::Pattern { .. } | Kind::Mirror { .. } | Kind::Hole { .. }) { continue; }
        let caption = row.name.strip_prefix(&item.name).unwrap();
        let eligible = !held && in_receipt != Some(row.id) && !caption.starts_with(" (failed")
            && !caption.starts_with(" (waiting") && !matches!(caption, " (checking)" | " (rolled back)" | " (suppressed)");
        let warning = eligible.then(|| panel_warning(s, row.id, &row.name)).flatten();
        let prefix = format!("{}: ", item.name);
        let named = status.split(&prefix).skip(1).filter(|text| by_count(text)
            || text.starts_with("The cut ") || text.starts_with("The tool adds ")
            || text.starts_with("The bodies ") || text.starts_with("The copies ")
            || text.starts_with("A copy ") || text.starts_with("The repeated feature ")).count();
        if let Some(words) = warning {
            total += 1;
            if total <= 3 {
                let expected = format!("{prefix}{words}");
                assert!(named <= 1, "duplicate notice for {} in {status}", row.name);
                assert_eq!(status.matches(&expected).count(), 1, "expected {expected:?} once in {status:?}");
                end += status[end..].find(&expected).unwrap_or_else(|| panic!("out of tree order: {status}")) + expected.len();
                continue;
            }
        }
        if !caption.starts_with(" (failed") {
            assert_eq!(named, 0, "unexpected notice for {} in {status}", row.name);
        }
    }
    let extra = total.saturating_sub(3);
    assert_eq!(status.matches(" more row").count(), usize::from(extra > 0), "{total} notices: {status}");
    if extra > 0 {
        let suffix = if extra == 1 { "1 more row has a notice".into() } else { format!("{extra} more rows have notices") };
        assert!(status[end..].contains(&suffix), "expected {suffix:?} in {status:?}");
    }
}

#[test]
fn selecting_a_short_row_says_its_count_once_without_its_name() {
    let (mut cx, mut app) = plate_with_a_point_off();
    select(&mut app, &mut cx, "Hole 1").unwrap();
    let expected = app.s.combination_notice(by_name(&app, "Hole 1")).unwrap();
    assert!(expected.starts_with("4 of 5 holes cut"), "{expected}");
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), format!("Selected Hole 1. {expected}"));
    for (status, _) in round(&mut app, &mut cx) {
        assert_eq!(status, format!("Selected Hole 1. {expected}"));
    }
}

fn empty() -> (Cx, App) {
    let (cx, mut app) = crate::tests::widget_tree_without_a_window();
    app.s.worker = Some(display_worker());
    (cx, app)
}

fn apart(app: &mut App, cx: &mut Cx, n: usize) -> String {
    for _ in 0..n {
        let a = app.s.doc.add(ShapeKind::Box);
        let b = app.s.doc.add(ShapeKind::Box);
        app.s.doc.set_position(a, [0.; 3]);
        app.s.doc.set_position(b, [60., 0., 0.]);
        app.s.doc.combine(CombineMode::Union, &[a, b]).unwrap();
    }
    rename_plate(app, cx)
}

#[test]
fn combine_warnings_past_three_are_counted_in_every_order() {
    run_named(&[
        Named { name: "four unions", start: empty, edit: |app, cx| apart(app, cx, 4), own: Some("Plate"),
            has: &["Union 1: The bodies do not touch", "Union 2: The bodies do not touch",
                "Union 3: The bodies do not touch", "1 more row has a notice"], not: &["Union 4:"], panel: &[] },
        Named { name: "five unions", start: empty, edit: |app, cx| apart(app, cx, 5), own: Some("Plate"),
            has: &["Union 1: The bodies do not touch", "Union 2: The bodies do not touch",
                "Union 3: The bodies do not touch", "2 more rows have notices"], not: &["Union 4:", "Union 5:"], panel: &[] },
    ]);
}

fn mirror(app: &mut App, cx: &mut Cx) -> String {
    let stock = app.s.doc.add(ShapeKind::Box);
    let tool = app.s.doc.add(ShapeKind::Box);
    app.s.doc.set_position(stock, [0.; 3]);
    app.s.doc.set_position(tool, [0., 16., 0.]);
    let seed = app.s.doc.combine(CombineMode::Union, &[stock, tool]).unwrap();
    app.s.doc.mirror_with_mode(seed, Plane3::Yz, 0., true, false).unwrap();
    rename_plate(app, cx)
}

#[test]
fn a_repeat_that_adds_nothing_is_said_in_every_order() {
    run_named(&[Named { name: "a mirror on its seed", start: empty, edit: mirror, own: Some("Plate"),
        has: &["Mirror 1:", "no additional material"], not: &["Union 1:"], panel: &[] }]);
}
