
/// L5: before any delete, does each cell's part build, and does the cell's row itself build?
#[test]
fn l5_what_each_cell_builds_before_the_delete() {
    let mut rows_failing = 0; let mut total = 0;
    for entry in entries() {
        for way in Route::ALL {
            let Ok(mut b) = route(way) else { continue };
            let Ok((row, delete, expect)) = cell(entry, &mut b) else { continue };
            total += 1;
            let d = &b.d;
            let names: HashMap<ItemId, String> = d.items().iter().map(|i| (i.id, i.name.clone())).collect();
            let mut fails = vec![];
            let mut row_state = "not in a part's history".to_string();
            for root in d.roots().into_iter().filter(|r| r.is_body()).map(|r| r.id).collect::<Vec<_>>() {
                let h = d.build_history(root, &mut MeshEngine::new(), &|| false).unwrap();
                for (id, r) in &h.rows {
                    if *id == row { row_state = format!("failure={:?} waits={:?} mesh={}", r.failure.as_ref().map(|e| e.message.chars().take(70).collect::<String>()), r.waiting_for, r.mesh.is_some()); }
                    if r.failure.is_some() || r.waiting_for.is_some() { fails.push(names[id].clone()); }
                }
            }
            if row_state.starts_with("failure=Some") || row_state.contains("waits=Some") { rows_failing += 1; }
            println!("L5 {entry:?} by {way:?}: row {} ({expect:?}) delete {}: {row_state}; failing before: {fails:?}", names[&row], names[&delete]);
        }
    }
    println!("L5 {rows_failing} of {total} cells' rows fail or wait before anything is deleted");
}
