from pathlib import Path
p=Path('crates/model/tests/copykept.rs')
s=p.read_text().replace('A file that arrives with the repeat already gone keeps its words as saved.', 'A missing repeat without a record leaves its copy out of the displayed words.')
s=s.replace('''        t.eq(cell, "Properties", shown(&d, 5), &format!("{old} (owner removed)"));
        t.eq(cell, "the notice", Some(notices(&d)), &failure(Holder::Chamfer, &format!("{old} (owner removed)"), false));''','''        let edge = "Extrude 1 edge (Line 2 / end)";
        t.eq(cell, "Properties", shown(&d, 5), edge);
        t.eq(cell, "the notice", Some(notices(&d)), &failure(Holder::Chamfer, edge, false));''')
s=s.replace('an_unrecorded_repeat_leaves_only_the_whole_earlier_sentence','a_missing_kind_does_not_hide_the_remaining_rows')
s=s.replace('    let said = format!("{old} (owner removed)");','''    let before = "edge at Box 1 top / Hole 1 at Point 4, copy 3 of Linear Pattern 1 wall";
    let renamed = "edge at Box 1 top / Hole 1 at Point 4, copy 3 of Locating lugs wall";
    let lost = "edge at Box 1 top / Hole 1 at Point 4, copy 3 of Locating lugs (removed) wall";''')
s=s[:s.index('        // The second loss adds')] + '''        let (saved, said) = match stage {
            "opened" => (old, before),
            "renamed" | "undo" => (old, renamed),
            _ => (lost, lost),
        };
        t.eq(stage, "saved", stored(&d, 6), saved);
        t.eq(stage, "Properties", shown(&d, 6), said);
        t.eq(stage, "notice", Some(notices(&d)), &failure(Holder::Chamfer, said, false));
''' + s[s.index('        let line = d.finish_edges(6)'):]
s=s.replace('if at == "reopened" { two } else { "earlier sentence" }','"earlier sentence"')
p.write_text(s)
p=Path('crates/model/tests/copykept/records.rs')
s=p.read_text()
s=s[:s.index('        let mut want = expected')] + '''        let want = &expected.item(id).unwrap().pick_names;
        if got != want {
''' + s[s.index('            faults.push(format!("{stage} changed'):]
s=s[:s.index('            let said = if owners.is_empty()')] + '''            let said = if keep {
                words.as_str()
            } else if holder.edge() {
                "Extrude 1 edge (Line 2 / end)"
            } else {
                "the end of Extrude 1"
            };
''' + s[s.index('            cells += 1;'):]
s=s.replace('&expected, &said, &path','&expected, said, &path').replace('let words = "edge at Box 1 top / Hole 1 at Point 4, copy 3 of Locating lugs (removed) wall";','let words = "edge at Box 1 top / Hole 1 at Point 4 wall";')
s=s.replace('older_builds_return_the_mark_inside_the_name_intact','an_older_save_keeps_the_literal_name_only_in_the_stored_sentence')
s=s.replace('''        let words = format!("edge at Box 1 top / Hole 1 at Point 4, copy 3 of {label} (removed) wall");
        table.eq(label, "pick", shown(&d, 5), &words);
        table.eq(label, "saved", stored(&d, 5), &words);''','''        let saved = format!("edge at Box 1 top / Hole 1 at Point 4, copy 3 of {label} (removed) wall");
        let words = "edge at Box 1 top / Hole 1 at Point 4 wall";
        table.eq(label, "pick", shown(&d, 5), words);
        table.eq(label, "saved", stored(&d, 5), &saved);''')
s=s.replace('a_returned_piece_keeps_the_side_that_named_the_copy','a_returned_piece_names_the_border_without_the_lost_kind').replace('The maker usually omits an unknown border.', 'The face remains known after the kind is lost.')
s=s.replace('assert_eq!(shown(&back, id).as_deref(), Some(said));','''assert_eq!(stored(&back, id).as_deref(), Some(said));
    assert_eq!(shown(&back, id).as_deref(), Some("the end of Extrude 1, the piece beside the end of Extrude 1"));''')
s=s.replace('a_save_after_renaming_hands_the_current_sentence_to_an_older_build','a_save_after_renaming_preserves_the_stored_sentence_and_live_names_on_return')
s=s.replace('        let mut previous = format!("edge at Box 1 top / {was} wall");','''        let saved = format!("edge at Box 1 top / {was} wall");
        let mut previous = saved.clone();
        let returned_words = |stock: &str, renamed: bool| {
            let detail = match (mirror, renamed) {
                (true, true) => "Hole 1 at Point 4, copy 3 of Live rails",
                (true, false) => "Hole 1 at Point 4, copy 3 of Linear Pattern 1",
                (false, true) => "Ports at Point 4",
                (false, false) => "Hole 1 at Point 4",
            };
            format!("edge at {stock} top / {detail} wall")
        };
        let mut previous_return = returned_words("Box 1", false);''')
s=s.replace('            d.rename_row(row, name).unwrap();','            let current_return = returned_words("Base plate", row != 2);\n            d.rename_row(row, name).unwrap();')
s=s.replace('stored(&back, holder), words','stored(&back, holder), &saved').replace('table.eq(&at, "returned", shown(&returned, holder), words);','''let want = if stage == "undo" { &previous_return } else { &current_return };
                table.eq(&at, "returned", shown(&returned, holder), want);''').replace('            previous = current;', '            previous = current;\n            previous_return = current_return;')
s=s.replace('// reuse just its row. Neither may carry a stale description through Save.','// reuse just its row. Both preserve the stored description.').replace('stale_sentences_cannot_hide_in_the_original_bytes','an_untouched_file_keeps_its_original_description_and_bytes')
s=s.replace('table.eq(&at, "saved", stored(&back, id), &words);','table.eq(&at, "saved", stored(&back, id), "stale sentence");').replace('"edited bytes", Some(back.to_json()), &current','"original bytes", Some(back.to_json()), &stale')
p.write_text(s)
