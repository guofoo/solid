//! N-372. Follow the words through the same visibility boxes as a user.
//! Part 1 owns the pattern. Part 2, when present, owns the Union.
use super::*;

fn show_part(app: &mut App, cx: &mut Cx, target: &mut UiCheckTarget, id: ItemId, shown: bool) {
    let tree = app.ui.object_list(cx, ids!(object_list));
    target.draw(cx, &app.ui.widget(cx, ids!(object_list)), dvec2(230., 900.));
    let list = tree.portal_list(cx, ids!(list));
    let index = (0..app.s.tree_rows().len())
        .find(|&i| tree.target(i) == Some((id, true)))
        .unwrap();
    let (_, item) = list.get_item(index).unwrap();
    let uid = item.check_box(cx, ids!(shown)).widget_uid();
    let actions = cx.capture_actions(|cx| {
        cx.group_widget_actions(list.widget_uid(), item.widget_uid(), |cx| {
            cx.widget_action(uid, CheckBoxAction::Change(shown));
        })
    });
    app.handle_actions(cx, &actions);
    settle(app, cx);
    assert_eq!(app.s.doc.item(id).unwrap().visible, shown);
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Start {
    Empty,
    Pattern,
    Inspect,
    Tool,
    Union,
}
use Start::*;

// Independently price the actual pieces. The fixture fixes their owners and
// which part each checkbox hides, including the case where both are hidden.
fn follow(source: &str, label: &str, size: (u32, f64), hide: u8, after: bool, start: Start) -> Result<usize, String> {
    let (mut cx, mut app) = orders::opened_as_saved(source);
    let cx = &mut cx;
    round(&mut app, cx);
    let mut target = UiCheckTarget::new(cx);
    let (window, width) = size;
    let pattern = 7;
    let union = 32;
    let selected = match start {
        Pattern => Some(pattern),
        Inspect | Union => Some(union),
        _ => None,
    };
    let hidden = |id| hide & if id == pattern { 1 } else { 2 } != 0;
    let mut current = selected;
    let mut tool = start == Tool;
    for late in [false, true] {
        if after == late {
            for id in [pattern, union].into_iter().filter(|&id| hidden(id)) {
                show_part(&mut app, cx, &mut target, id, false);
            }
        }
        if !late {
            if let Some(id) = selected {
                click(&mut app, cx, id, false, false, if start == Inspect { 2 } else { 1 });
            } else if tool {
                press(&mut app, cx, ids!(fillet));
            } else {
                press(&mut app, cx, ids!(view_fit));
            }
        }
    }
    if after {
        current = current.filter(|&id| !hidden(id));
        tool = app.s.feature_pick.is_some();
    }
    let got = draw(&mut app, cx, &mut target, window);
    let pieces = app.status_said.1.as_ref().unwrap();
    let owners: Vec<_> = pieces
        .rows
        .iter()
        .map(|r| {
            if r.words.contains("lands off the part") {
                pattern
            } else if r.words.contains("bodies do not touch") {
                union
            } else {
                panic!("{label} unexpected piece {:?}", r.words)
            }
        })
        .collect();
    assert!(
        owners.contains(&pattern) && (label == "P12" || owners.contains(&union)),
        "{label}: {got}"
    );
    let (want, missing) = (0..=owners.len())
        .rev()
        .find_map(|n| {
            let missing = &owners[n..];
            let mut sentences = vec![pieces.receipt.clone()];
            sentences.extend(pieces.rows[..n].iter().map(|r| r.words.clone()));
            sentences.extend(pieces.after.clone());
            let here = current.is_some_and(|id| missing.contains(&id));
            let away = missing.iter().any(|&id| Some(id) != current);
            let ends = match (
                missing.contains(&pattern) && hidden(pattern),
                missing.contains(&union) && hidden(union),
            ) {
                (true, true) => "show Part 1 and Part 2, then select their marked rows in the tree",
                (true, false) if missing.contains(&union) && !here => {
                    "show Part 1, then select the marked rows in the tree"
                }
                (false, true) if missing.contains(&pattern) && !here => {
                    "show Part 2, then select the marked rows in the tree"
                }
                (true, false) => "show Part 1, then select Linear Pattern 1 in the tree",
                (false, true) => "show Part 2, then select Union 1 in the tree",
                _ => "",
            };
            if !ends.is_empty() {
                let lead = if tool {
                    "There is more: leave the tool, "
                } else if here {
                    "Read the notice in Properties, then "
                } else {
                    "There is more: "
                };
                sentences.push(format!("{lead}{ends}"));
            } else if !missing.is_empty() {
                sentences.push(
                    match (here, away) {
                        (true, false) => "The rest is in Properties",
                        (true, true) => "The rest is in Properties and at the other marked rows in the tree",
                        _ if current.is_some() => "There is more: select another marked row in the tree to read it",
                        _ if tool => "There is more: leave the tool, then select a marked row in the tree to read it",
                        _ => "There is more: select a marked row in the tree to read it",
                    }
                    .to_string(),
                );
            }
            let words = join_status(&sentences);
            (app.bar_lines(cx, &words, width) <= 3).then_some((words, missing))
        })
        .unwrap();
    if got != want {
        return Err(format!("got {got:?}, expected {want:?}"));
    }
    if tool {
        key(&mut app, cx, KeyCode::Escape);
    }
    let verify = |app: &App, cx: &Cx, id| {
        let notice = app.s.change_notice(id).unwrap();
        if app.s.props_item != Some(id) || !app.ui.label(cx, ids!(selection_note)).text().contains(&notice) {
            return Err(format!("following {got:?} missed {notice}"));
        }
        Ok(())
    };
    if let Some(id) = current.filter(|id| missing.contains(id)) {
        verify(&app, cx, id)?;
    }
    for &id in missing.iter().filter(|&&id| hidden(id)) {
        show_part(&mut app, cx, &mut target, id, true);
    }
    for &id in missing.iter().filter(|&&id| Some(id) != current) {
        click(&mut app, cx, id, false, false, 1);
        verify(&app, cx, id)?;
    }
    Ok(missing.len())
}

#[test]
fn every_omission_leads_to_the_whole_notice_even_when_hidden() {
    let mut failures = vec![];
    let widths = readout::measured(WINDOWS);
    for original in [true, false] {
        let (mut cells, mut visits, mut faults) = (0, 0, 0);
        for (label, source) in [
            ("P12", measured_part!("P12")),
            ("P12U", measured_part!("P12U")),
            ("P6U", measured_part!("P6U")),
        ] {
            for size in widths {
                for hide in 0..=if label == "P12" { 1 } else { 3 } {
                    for after in [false, true] {
                        for start in [Empty, Pattern, Inspect, Tool, Union] {
                            if label == "P12" && matches!(start, Inspect | Union) {
                                continue;
                            }
                            if !after
                                && (start == Pattern && hide & 1 != 0
                                    || matches!(start, Inspect | Union) && hide & 2 != 0)
                            {
                                continue;
                            }
                            let measured = size.0 != 1000
                                && !after
                                && hide != 3
                                && !(start == Union && label == "P6U" && size.0 == 1320);
                            if measured != original || after && hide == 0 {
                                continue;
                            }
                            cells += 1;
                            match follow(source, label, size, hide, after, start) {
                                Ok(n) => visits += n,
                                Err(reason) => {
                                    faults += 1;
                                    failures.push(format!(
                                        "{label} {} hide={hide} after={after} {start:?} {reason}",
                                        size.0
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
        eprintln!("hidden original={original} {cells} cells, {visits} visits, {faults} faults");
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_refused_click_names_the_part_and_does_not_select_it() {
    let (mut cx, mut app) = orders::opened_as_saved(measured_part!("P12"));
    round(&mut app, &mut cx);
    let mut target = UiCheckTarget::new(&mut cx);
    show_part(&mut app, &mut cx, &mut target, 7, false);
    click(&mut app, &mut cx, 7, false, false, 1);
    assert!(app.s.inputs().rows().is_empty());
    assert_eq!(
        draw(&mut app, &mut cx, &mut target, 760),
        "Show Part 1 to select its rows. Then select Linear Pattern 1 in the tree to read the notice"
    );
}
