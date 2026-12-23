
// ---- review DX probe (removed after the run): the Rebuild width one step to the side ----
fn dx_case_app(case: usize, win_w: f64, text: &str, pre_warm: bool) -> (f64, f64, f64, f64, f64) {
    let (mut fcx, mut fapp) = crate::tests::widget_tree_without_a_window();
    let fid = fapp.s.doc.add(ShapeKind::Box);
    let fmesh = MeshEngine::new().build(&fapp.s.doc.solid_of(fid).unwrap());
    assert_eq!(fapp.s.accept_body(fid, fmesh), None);
    fapp.s.set_input_rows(vec![fid]);
    fapp.refresh_panels(&mut fcx);
    {
        let mut rb = fapp.ui.button(&fcx, ids!(rebuild));
        let fcx_ref = &mut fcx;
        match case {
            0 => {}
            1 => {
                let pad = Inset { left: 0.0, right: 0.0, top: 3.0, bottom: 3.0 };
                script_apply_eval!(fcx_ref, rb, { padding: #(pad) });
            }
            2 => {
                let pad = Inset { left: 30.0, right: 30.0, top: 3.0, bottom: 3.0 };
                script_apply_eval!(fcx_ref, rb, { padding: #(pad) });
            }
            3 => {
                script_apply_eval!(fcx_ref, rb, { width: 90 });
            }
            4 => {
                let m = Inset { left: 10.0, right: 10.0, top: 0.0, bottom: 0.0 };
                script_apply_eval!(fcx_ref, rb, { margin: #(m) });
            }
            5 => {
                script_apply_eval!(fcx_ref, rb, { text: "Rebuild the part" });
            }
            6 => {
                script_apply_eval!(fcx_ref, rb, { text: "Go" });
            }
            _ => unreachable!(),
        }
    }
    fapp.ui.widget(&fcx, ids!(rebuild)).set_visible(&mut fcx, true);
    let mut ft = UiCheckTarget::new(&mut fcx);
    let fbody = fapp.ui.widget(&fcx, ids!(body));
    if pre_warm {
        fapp.ui.label(&fcx, ids!(build_state)).set_text(&mut fcx, "x");
        for _ in 0..3 {
            ft.draw(&mut fcx, &fbody, dvec2(win_w, 1050.));
        }
    }
    fapp.ui.label(&fcx, ids!(build_state)).set_text(&mut fcx, text);
    ft.draw(&mut fcx, &fbody, dvec2(win_w, 1050.));
    let bsr_f1 = rect_of(&fcx, &fapp, "build_state_row").size.y;
    for _ in 0..2 {
        ft.draw(&mut fcx, &fbody, dvec2(win_w, 1050.));
    }
    let bsr_f3 = rect_of(&fcx, &fapp, "build_state_row").size.y;
    let rb_w = rect_of(&fcx, &fapp, "rebuild").size.x;
    let bs_w = rect_of(&fcx, &fapp, "build_state").size.x;
    // the rows the label really lays out at its drawn width, against the rows its slot holds
    let (rows_real, step) = measure_rows(&mut fcx, &fapp, "build_state", bs_w, text);
    let slot_rows = ((bsr_f3 - 74.0) / step).round() + 3.0;
    (bsr_f1, bsr_f3, rb_w, rows_real as f64, slot_rows)
}

fn dx_text(n: usize) -> String {
    let line = format!("Rebuild probe {}", "i".repeat(n));
    format!("{line}\n{line}\n{line}")
}

#[test]
fn probe_dx_rebuild_width_steps() {
    let names = ["theme", "padding 0", "padding 30", "fixed width 90", "margin 10+10", "label 'Rebuild the part'", "label 'Go'"];
    let mut rows = vec!["case\twin\tn_boundary_truth\tn_boundary_frame1\tn_boundary_frame3\trebuild_drawn_w\tclipped_at".to_string()];
    let mut bad = Vec::new();
    for case in 0..names.len() {
        for &win_w in &WINDOW_WIDTHS {
            // boundary: least n at which the slot grows past 74
            let search = |pick: &dyn Fn(usize) -> bool| -> usize {
                let (mut lo, mut hi) = (0usize, 160usize);
                assert!(pick(hi), "160 i's do not wrap");
                while lo < hi {
                    let mid = (lo + hi) / 2;
                    if pick(mid) { hi = mid } else { lo = mid + 1 }
                }
                lo
            };
            let truth = search(&|n| dx_case_app(case, win_w, &dx_text(n), true).1 > 74.5);
            let f1 = search(&|n| dx_case_app(case, win_w, &dx_text(n), false).0 > 74.5);
            let f3 = search(&|n| dx_case_app(case, win_w, &dx_text(n), false).1 > 74.5);
            let (_, _, rb_w, _, _) = dx_case_app(case, win_w, &dx_text(truth), true);
            // clipping: any n near the boundary where the label lays out more rows than its slot holds
            let mut clipped = Vec::new();
            for n in truth.saturating_sub(4)..truth + 4 {
                for warm in [false] {
                    let (_, _, _, real, slot) = dx_case_app(case, win_w, &dx_text(n), warm);
                    if real > slot + 0.5 {
                        clipped.push(format!("n={n}{} real={real} slot={slot}", if warm { "w" } else { "" }));
                    }
                }
            }
            rows.push(format!("{}\t{win_w}\t{truth}\t{f1}\t{f3}\t{rb_w:.2}\t{}", names[case], clipped.join(",")));
            if truth != f1 || truth != f3 || !clipped.is_empty() {
                bad.push(format!("{} @ {win_w}: truth {truth} f1 {f1} f3 {f3} clipped {clipped:?}", names[case]));
            }
        }
    }
    let out = std::path::Path::new("/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dx/item3-width.tsv");
    std::fs::write(out, rows.join("\n") + "\n").unwrap();
    // cost in counts: draws of a fresh panel against the slow path of rebuild_width_now
    let (mut fcx, mut fapp) = crate::tests::widget_tree_without_a_window();
    let fid = fapp.s.doc.add(ShapeKind::Box);
    let fmesh = MeshEngine::new().build(&fapp.s.doc.solid_of(fid).unwrap());
    assert_eq!(fapp.s.accept_body(fid, fmesh), None);
    fapp.s.set_input_rows(vec![fid]);
    fapp.refresh_panels(&mut fcx);
    fapp.ui.widget(&fcx, ids!(rebuild)).set_visible(&mut fcx, true);
    fapp.ui.label(&fcx, ids!(build_state)).set_text(&mut fcx, "approximate: the exact worker could not start");
    let mut ft = UiCheckTarget::new(&mut fcx);
    let fbody = fapp.ui.widget(&fcx, ids!(body));
    crate::readouts::DX_CALLS.with(|c| c.set((0, 0)));
    let mut counts = Vec::new();
    for i in 0..10 {
        ft.draw(&mut fcx, &fbody, dvec2(1320., 1050.));
        let (all, slow) = crate::readouts::DX_CALLS.with(|c| c.get());
        counts.push(format!("after draw {}: calls={all} slow={slow}", i + 1));
        if i == 4 {
            // hidden then shown again (as after a press and a second failure)
            fapp.ui.widget(&fcx, ids!(rebuild)).set_visible(&mut fcx, false);
            ft.draw(&mut fcx, &fbody, dvec2(1320., 1050.));
            fapp.ui.widget(&fcx, ids!(rebuild)).set_visible(&mut fcx, true);
            counts.push("  (hidden for one draw, shown again)".into());
        }
    }
    std::fs::write(
        "/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dx/item3-width-cost.txt",
        counts.join("\n") + "\n",
    )
    .unwrap();
    assert!(bad.is_empty(), "width probe rows not equal:\n{}", bad.join("\n"));
}
