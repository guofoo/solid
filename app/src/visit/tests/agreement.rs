use super::*;

pub(super) fn shown_selection(cx: &Cx, app: &App) -> Vec<(ItemId, bool)> {
    app.ui.object_list(cx, ids!(object_list)).lit_rows().iter().map(|r| (r.id, r.heading)).collect()
}

pub(super) fn agree(cx: &Cx, app: &App) -> Result<(), String> {
    let lit = shown_selection(cx, app);
    let status = app.ui.label(cx, ids!(status)).text();
    let props = app.ui.view(cx, ids!(name_row)).visible().then(|| app.ui.text_input(cx, ids!(name)).text());
    let title = |id, heading| if heading { app.s.doc.part_name(id) }
        else { app.s.doc.item(id).map(|item| item.name.clone()) };
    let expected = match lit.as_slice() { &[(id, heading)] => title(id, heading), _ => None };
    // While the name holds the keys (Rename, N-633), it shows the person's draft, not yet the
    // row's name: the cell that typed it asserts the draft (`menus::walk`, N-656 round 3).
    let drafting = cx.has_key_focus(app.ui.widget(cx, ids!(name)).area()) && props.is_some() && expected.is_some();
    if props != expected && !drafting { return Err(format!("tree {lit:?}, Properties {props:?}, expected {expected:?}")); }
    let selection_words = app.s.selection_status();
    if (status.starts_with("Nothing selected") || status.starts_with("Selected ")) && !status.starts_with(&selection_words) {
        return Err(format!("status {status}, selection {selection_words}"));
    }
    let named = match lit.as_slice() {
        [] => selection_words == "Nothing selected" || selection_words.ends_with("The feature could not be identified"),
        [row] => {
            let name = expected.as_deref().unwrap();
            let hits = app.s.selected_value();
            if let Some(hit) = hits.parts().last() {
                let raw = app.s.part_words(hit).ok();
                let kind = if matches!(hit.part, Part::Face(_)) { "face" } else { "edge" };
                raw.is_some_and(|words| (words.contains(name) && selection_words == format!("Selected {words}"))
                    || selection_words == format!("Selected the {kind} of {name} ({words})"))
                    || row.1 && selection_words == format!("Selected {name}")
            } else { selection_words == format!("Selected {name}") }
        }
        _ => selection_words.strip_prefix(&format!("Selected {} objects: ", lit.len())).is_some_and(|words|
            lit.iter().all(|&(id, h)| title(id, h).is_some_and(|name| words.split(", ").any(|w| w == name)))),
    };
    if !named { return Err(format!("selection {selection_words}, lit {lit:?}")); }
    let picked = app.ui.object_list(cx, ids!(object_list)).picked_rows();
    if app.s.visit.is_none() {
        if !picked.is_empty() { return Err(format!("amber rows {picked:?} after the tool ended")); }
    } else {
        let operands = app.s.inputs();
        let mut expected: Vec<_> = operands.rows().iter().filter(|id| !operands.subpart_owners().contains(id))
            .map(|&id| (id, operands.heading_ids().contains(&id))).collect();
        let operand_count = expected.len() + operands.parts().len();
        for hit in operands.parts() {
            if let Some(id) = app.s.picked_delete_row(hit) {
                if !expected.contains(&(id, false)) { expected.push((id, false)); }
            }
        }
        let mut actual = picked;
        actual.sort_unstable();
        expected.sort_unstable();
        if expected != actual { return Err(format!("tool operands {expected:?}, amber {actual:?}")); }
        if let Some(rest) = status.strip_prefix("Picked: ") {
            let words = rest.split(". ").next().unwrap().trim_end_matches('.');
            let named = operands.parts().iter().any(|p| app.s.part_words(p).is_ok_and(|s| words == s))
                || expected.iter().any(|&(id, h)| title(id,h).is_some_and(|s| s == words))
                || words == format!("{operand_count} objects");
            if !named { return Err(format!("{status}, amber {actual:?}")); }
        }
    }
    Ok(())
}

pub(super) fn saved(app: &mut App) -> Vec<u8> {
    let place = crate::tests::temp_place::TempPlace::new("visit-delete");
    let path = place.join("after.solid");
    app.s.doc.save(&path).unwrap();
    std::fs::read(path).unwrap()
}

pub(super) fn delete_lit(bytes: &str, shown: &[(ItemId, bool)], last: End) -> Vec<u8> {
    let (mut cx, mut app, _) = fixture();
    app.s.doc = Document::from_json(bytes).unwrap();
    app.refresh_panels(&mut cx);
    for (i, &(id, heading)) in shown.iter().enumerate() {
        app.pick_tree_row(&mut cx, id, heading, i > 0, false);
    }
    end(&mut cx, &mut app, last).unwrap();
    let mut expected = Document::from_json(bytes).unwrap();
    let ids: Vec<_> = shown.iter().map(|r| r.0).collect();
    let headings = shown.iter().filter_map(|&(id, heading)| heading.then_some(id)).collect();
    if last == End::DeletePart || shown.iter().all(|r| r.1) {
        let roots: Vec<_> = ids.iter().filter_map(|&id| expected.part_of(id)).collect();
        expected.remove_parts(&roots);
    } else if let Ok(plan) = expected.delete_plan(&ids, &headings) {
        if plan.asks() { let _ = expected.delete_planned(&plan); }
        else { let _ = expected.delete_unasked(&ids, &headings); }
    }
    let bytes = saved(&mut app);
    assert_eq!(std::str::from_utf8(&bytes).unwrap(), expected.to_json(), "ordinary {last:?} on {shown:?}");
    bytes
}
