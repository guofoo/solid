//! Laws 1–4 for Properties settles (propswrap1 round 2, review DB).
//!
//! Generated from the engine's own list of approximation reasons (checked against
//! `crates/engine/src/`), plus exact settle and refusals, against `measure` and `mass_note`
//! shapes of 1, 2 and 3+ rows (and shrinking transitions) at window widths 483, 1320 and 1600.
use crate::*;
use makepad_widgets::ui_checks::UiCheckTarget;
use solid_engine::Engine;

const WINDOW_WIDTHS: [f64; 3] = [483., 1320., 1600.];

#[derive(Clone, Copy)]
struct SettleOutcome {
    /// Short identifier (for Approximation variants, the exact variant name; for Explained
    /// reasons, the literal substring from `crates/engine/src/`).
    key: &'static str,
    /// Exact text placed in `build_state` after settle.
    text: &'static str,
    /// Whether `rebuild` button is shown beside `build_state` (timed out / watchdog / stuck).
    rebuild: bool,
    /// Whether `size_note_slot` and `mass_note_slot` hide (failed body without recovered mesh).
    failed: bool,
}

/// Every settle outcome the app can show in `build_state`: exact (clears), refusals (failed and
/// recovered), every variant of `crates/engine/src/approximation.rs::Approximation`, and every
/// `explain(...)` / `unsupported(...)` / `Approximation::Explained(...)` reason in
/// `crates/engine/src/`.
const SETTLE_OUTCOMES: &[SettleOutcome] = &[
    // Exact settle (clears build_state).
    SettleOutcome {
        key: "Exact",
        text: "",
        rebuild: false,
        failed: false,
    },
    // Refusals (failed body: size_note_slot and mass_note_slot hidden; 158 px available -> 8 rows).
    SettleOutcome {
        key: "RefusalFailedShort",
        text: "The body could not be hollowed with 0.05 mm walls. Try a thinner wall.",
        rebuild: false,
        failed: true,
    },
    SettleOutcome {
        key: "RefusalFailedLong",
        text: "The face of Lower main structural mounting block with four counterbored clearance holes and secondary datum reference boss is 0.000597 mm wide beside an edge this fillet runs on to from the edge picked, Extrude 1 edge (Line 1 / Line 2). Two 50 mm fillets need 100 mm. Press Edit Sketch, click the lost curve, then press Release Reference to keep it as a sketch curve, Shift-click a new edge and press Replace Reference, or press Delete to remove it",
        rebuild: false,
        failed: true,
    },
    // Refusals on a recovered body (size_note_slot and mass_note_slot stay visible).
    SettleOutcome {
        key: "RefusalRecoveredShort",
        text: "The fillet is too large. Type a smaller radius",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "RefusalRecoveredLong",
        text: "The face of Extrude 1 is 0.000597 mm wide beside an edge this chamfer runs on to from the edge picked, Extrude 1 edge (Line 1 / Line 2). Two 100000000 mm chamfers need 200000000 mm. Type a smaller size",
        rebuild: false,
        failed: false,
    },
    // --- All 16 variants of enum Approximation (crates/engine/src/approximation.rs) ---
    SettleOutcome {
        key: "General",
        text: "approximate: the exact kernel could not verify this shape",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "CurvedRibContact",
        text: "approximate: a curved Rib contact requires a tessellated section",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "TriangleBudget",
        text: "approximate: the exact surface needs too many triangles",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "Triangles",
        text: "approximate: the exact surface failed its triangle check",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "Volume",
        text: "approximate: the exact volume could not be verified",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "Finish",
        text: "approximate: the exact finish could not be verified. Try a smaller size",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "FinishDetail",
        text: "approximate: The exact kernel reports that the 3 mm chamfer does not fit: a face beside the selected edges is 0.000597 mm wide, narrower than that (a smaller size, or more material beside the edge).",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "Shell",
        text: "approximate: the exact shell could not be verified. Try a thinner wall",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "TimedOut",
        text: "approximate: the exact build timed out",
        rebuild: true,
        failed: false,
    },
    SettleOutcome {
        key: "Watchdog",
        text: "approximate: the exact build stopped at its elapsed time limit. Choose Rebuild in the row's menu (right button) to try again",
        rebuild: true,
        failed: false,
    },
    SettleOutcome {
        key: "Stuck",
        text: "approximate: the exact build did not finish in two minutes of processor time. Suppress the last feature or make it simpler (fewer copies, a smaller fillet) to get an exact body",
        rebuild: true,
        failed: false,
    },
    SettleOutcome {
        key: "MeshOnly",
        text: "approximate: mesh-only mode is selected",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "Panicked",
        text: "approximate: an internal error stopped the exact build",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "WorkerStart",
        text: "approximate: the exact worker could not start",
        rebuild: false,
        failed: false,
    },
    // All four texts `Shared::on_exit` (`crates/engine/src/display_worker.rs`) × `solid_worker::Exit`
    // (`crates/worker/src/lib.rs`) can place in `Approximation::WorkerStopped`.
    SettleOutcome {
        key: "WorkerStopped",
        text: "approximate: The display refinement worker panicked",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "WorkerStoppedRefinementStopped",
        text: "approximate: The display refinement worker stopped",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "WorkerStoppedPreviewPanicked",
        text: "approximate: The display preview worker panicked",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "WorkerStoppedPreviewStopped",
        text: "approximate: The display preview worker stopped",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "Explained",
        text: "approximate: a wall of 5 mm is thicker than the 2 mm round at (10, 20, 30) allows: its inside would turn inside out there",
        rebuild: false,
        failed: false,
    },
    // --- Every explain(...) / unsupported(...) / Approximation::Explained(...) in crates/engine/src/ ---
    SettleOutcome {
        key: "the exact kernel could not offset the shell walls inward by",
        text: "approximate: the exact kernel could not offset the shell walls inward by 5 mm",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "the partial revolve did not preserve every face of the section",
        text: "approximate: the partial revolve did not preserve every face of the section",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "the partial revolve's volume disagrees with its section",
        text: "approximate: the partial revolve's volume disagrees with its section",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "a hole on a curved face needs a flat entry for an exact cut",
        text: "approximate: a hole on a curved face needs a flat entry for an exact cut",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "a placement scaled by",
        text: "approximate: a placement scaled by [1.0, 2.0, 1.0], which the exact kernel does not measure true",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "modelling steps",
        text: "approximate: more than 64 modelling steps",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "a sketch detail is smaller than the exact surface tolerance",
        text: "approximate: a sketch detail is smaller than the exact surface tolerance",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "tools",
        text: "approximate: more than 128 tools",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "inside a combination is built from triangles",
        text: "approximate: a ball inside a combination is built from triangles",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "outlines in the sketch",
        text: "approximate: more than 256 outlines in the sketch",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "an outline crosses itself",
        text: "approximate: an outline crosses itself",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "the sketch outlines touch or cross",
        text: "approximate: the sketch outlines touch or cross",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "tools in the sketch",
        text: "approximate: more than 128 tools in the sketch",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "this draft needs a circular sketch for an exact build",
        text: "approximate: this draft needs a circular sketch for an exact build",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "a dimension is outside the exact size range",
        text: "approximate: a dimension is outside the exact size range",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "this sweep needs a straight path for an exact build",
        text: "approximate: this sweep needs a straight path for an exact build",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "the exact sweep needs an open path and valid sketch planes",
        text: "approximate: the exact sweep needs an open path and valid sketch planes",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "revolving a circle uses triangles",
        text: "approximate: revolving a circle uses triangles",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "an exact revolve needs one outline",
        text: "approximate: an exact revolve needs one outline",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "the profile is too close to the axis for an exact partial revolve",
        text: "approximate: the profile is too close to the axis for an exact partial revolve",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "too many edges to finish at once. Pick fewer edges",
        text: "approximate: too many edges to finish at once. Pick fewer edges",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "the finish is too large for this rim. Try a smaller size",
        text: "approximate: the finish is too large for this rim. Try a smaller size",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "the shell opening has no unique face on its input",
        text: "approximate: the shell opening has no unique face on its input",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "more than 4096 hole entries",
        text: "approximate: more than 4096 hole entries",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "copies",
        text: "approximate: more than 128 copies",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "this feature on a ball uses triangles",
        text: "approximate: this feature on a ball uses triangles",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "this feature on a torus uses triangles",
        text: "approximate: this feature on a torus uses triangles",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "this feature on a pointed cone uses triangles",
        text: "approximate: this feature on a pointed cone uses triangles",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "more than 4096 feature copies",
        text: "approximate: more than 4096 feature copies",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "the path between sections is not perpendicular to the sketch",
        text: "approximate: the path between sections is not perpendicular to the sketch",
        rebuild: false,
        failed: false,
    },
    // Loft reasons (crates/engine/src/exact/recipe/loft.rs)
    SettleOutcome {
        key: "an exact loft needs two sections",
        text: "approximate: an exact loft needs two sections",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "an exact loft needs a gap from 0.05 to 100000 mm",
        text: "approximate: an exact loft needs a gap from 0.05 to 100000 mm",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "a loft between a round and a straight-sided section uses triangles",
        text: "approximate: a loft between a round and a straight-sided section uses triangles",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "an exact loft needs the sides of the rectangles to be parallel",
        text: "approximate: an exact loft needs the sides of the rectangles to be parallel",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "an exact loft needs identical outlines here, directly in line",
        text: "approximate: an exact loft needs identical outlines here, directly in line",
        rebuild: false,
        failed: false,
    },
];

/// Guard: every variant of `Approximation` in `crates/engine/src/approximation.rs` and every
/// `explain(...)`, `unsupported(...)`, `Approximation::Explained(...)` literal across
/// `crates/engine/src/` is represented in `SETTLE_OUTCOMES`.
#[test]
fn every_engine_approximation_reason_is_in_the_settle_table() {
    let root = crate::tests::sources::root();
    let approx_src = std::fs::read_to_string(root.join("crates/engine/src/approximation.rs")).unwrap();
    let enum_start = approx_src.find("enum Approximation {").expect("enum Approximation");
    let enum_body = &approx_src[enum_start..];
    let enum_body = &enum_body[enum_body.find('{').unwrap() + 1..enum_body.find('}').unwrap()];
    let mut missing = Vec::new();
    for line in enum_body.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") {
            continue;
        }
        let variant = trimmed
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .next()
            .unwrap_or("");
        if !variant.is_empty() && !SETTLE_OUTCOMES.iter().any(|o| o.key == variant) {
            missing.push(format!("Approximation::{variant}"));
        }
    }

    // Walk every production .rs file in crates/engine/src/ for explain(...), unsupported(...),
    // and Approximation::Explained(...) string literals.
    let engine_src = root.join("crates/engine/src");
    for path in crate::tests::sources::rust_files()
        .into_iter()
        .filter(|p| p.starts_with(&engine_src))
    {
        let text = std::fs::read_to_string(&path).unwrap();
        // Strip #[cfg(test)] tail if present.
        let prod = text.split("#[cfg(test)]").next().unwrap_or(&text);
        let rel = path.strip_prefix(root).unwrap().to_string_lossy();
        for needle in ["explain(", "unsupported(", "Approximation::Explained("] {
            let mut rest = prod;
            while let Some(at) = rest.find(needle) {
                let after = &rest[at + needle.len()..];
                // Extract the first balanced (...) call arguments.
                let mut depth = 1i32;
                let mut end = after.len();
                for (i, c) in after.char_indices() {
                    if c == '(' {
                        depth += 1;
                    } else if c == ')' {
                        depth -= 1;
                        if depth == 0 {
                            end = i;
                            break;
                        }
                    }
                }
                let args = &after[..end];
                // Collect every double-quoted literal inside args.
                let mut lit_rest = args;
                while let Some(q1) = lit_rest.find('"') {
                    let s = &lit_rest[q1 + 1..];
                    let Some(q2) = s.find('"') else { break };
                    let literal = &s[..q2];
                    lit_rest = &s[q2 + 1..];
                    if literal.len() < 8 {
                        continue;
                    }
                    // Strip format placeholders `{...}` and compare the longest static chunk.
                    let chunk = literal
                        .split('{')
                        .flat_map(|p| p.split('}').last())
                        .max_by_key(|p| p.len())
                        .unwrap_or(literal)
                        .trim();
                    if chunk.len() >= 5
                        && !SETTLE_OUTCOMES
                            .iter()
                            .any(|o| o.text.contains(chunk) || o.key.contains(chunk))
                    {
                        missing.push(format!("{rel}: {needle}{literal:?})"));
                    }
                }
                rest = &after[end..];
            }
        }
    }
    assert!(
        missing.is_empty(),
        "engine approximation reasons missing from SETTLE_OUTCOMES:\n{}",
        missing.join("\n")
    );
}

#[derive(Clone, Copy)]
struct BodyShape {
    name: &'static str,
    /// (measure, body_mass, mass_note) during preview.
    preview: (&'static str, &'static str, &'static str),
    /// (measure, body_mass, mass_note) after settle (for non-failed settles).
    settled: (&'static str, &'static str, &'static str),
    /// Whether both preview and settled figures fit `main`'s 42 / 20 / 42 slots.
    figures_fit_main: bool,
}

const BODY_SHAPES: &[BodyShape] = &[
    // 1-row measure, 1-row mass_note (fits main).
    BodyShape {
        name: "1-row measure & 1-row note",
        preview: (
            "about 1 x 2 x 3 mm, about 6 mm3",
            "Mass about 0.006 g",
            "about 22 mm2, centre (0, 0, 0)",
        ),
        settled: (
            "1 x 2 x 3 mm, volume 6 mm3",
            "Mass 0.006 g",
            "area 22 mm2, centre (0, 0, 0)",
        ),
        figures_fit_main: true,
    },
    // 2-row -> 1-row shrinking transition inside fitting slots (like probe-ordinary / probe-tiny-box).
    BodyShape {
        name: "2-row to 1-row ordinary (40x20x10)",
        preview: (
            "about 40 x 20 x 10 mm, about 8000 mm3",
            "Mass about 8 g",
            "about 2800 mm2, centre (0, 0, 0) (approximate)",
        ),
        settled: (
            "40 x 20 x 10 mm, volume 8000 mm3",
            "Mass 8 g",
            "area 2800 mm2, centre (0, 0, 0)",
        ),
        figures_fit_main: true,
    },
    // 2-row measure & 2-row mass_note throughout (like Loft 1 in demos/v0.14.sh).
    BodyShape {
        name: "2-row measure & 2-row note (Loft 1)",
        preview: (
            "about 24 x 36 x 24 mm, about 14658 mm3",
            "Mass about 14.658 g",
            "about 3826 mm2, centre (0, 17.5, 0) (approximate)",
        ),
        settled: (
            "about 24 x 36 x 24 mm, about 14658 mm3",
            "Mass about 14.658 g",
            "about 3826 mm2, centre (0, 17.5, 0) (approximate)",
        ),
        figures_fit_main: true,
    },
    // 3+ row measure & 3+ row mass_note (like box3 / 99999.999 Extrude — does NOT fit main).
    BodyShape {
        name: "3-row measure & 3-row note (box3 / 99999 Extrude)",
        preview: (
            "about 100000000 x 120000000 x 60000000 mm, about 1600000000000000 mm3",
            "Mass about 1600000000 kg",
            "about 62400000000000000 mm2, centre (-10000000, 60000000, 0) (approximate)",
        ),
        settled: (
            "99999.999 x 99999.999 x 99999.999 mm, volume 999999970000000 mm3",
            "Mass 999999970 kg",
            "area 59999999000 mm2, centre (-123456.789, -234567.891, -345678.912)",
        ),
        figures_fit_main: false,
    },
    // 4-row measure & 2-row mass shrinking to 3-row measure & 1-row mass while same item selected (law 4).
    BodyShape {
        name: "4-row to 3-row shrinking long figures (law 4 hold)",
        preview: (
            "about 100000000 x 120000000 x 60000000 mm, about 719999999999999966445568 mm3",
            "Mass about 720000000000000000 kg",
            "about 62400000000000000 mm2, centre (-5519117041771.272, -5519117041771.272, -5519117041771.272) (approximate)",
        ),
        settled: (
            "about 100000000 x 120000000 x 60000000 mm, about 1600000000000000 mm3",
            "Mass about 1600000000 kg",
            "about 62400000000000000 mm2, centre (-10000000, 60000000, 0) (approximate)",
        ),
        figures_fit_main: false,
    },
];

const TRACKED_READOUTS: [&str; 4] = ["measure", "body_mass", "mass_note", "build_state"];
const TRACKED_FIELDS: [&str; 9] = [
    "position_heading",
    "pos_x",
    "pos_y",
    "pos_z",
    "rot_x",
    "rot_y",
    "rot_z",
    "density",
    "colour_row",
];

fn rect_of(cx: &Cx, app: &App, name: &str) -> Rect {
    app.ui.widget(cx, &[LiveId::from_str(name)]).area().rect(cx)
}

fn measure_rows(cx: &mut Cx, app: &App, label_name: &str, width: f64, text: &str) -> (usize, f64) {
    let label = app.ui.label(cx, &[LiveId::from_str(label_name)]);
    let inner = label.borrow().unwrap();
    let scale = inner.draw_text.font_scale as f64;
    let step = (inner
        .draw_text
        .layout(cx, 0., 0., None, false, Align::default(), "A\nB")
        .size_in_lpxs
        .height
        - inner
            .draw_text
            .layout(cx, 0., 0., None, false, Align::default(), "A")
            .size_in_lpxs
            .height) as f64
        * scale;
    if text.is_empty() {
        return (0, step);
    }
    let laid = inner
        .draw_text
        .layout(cx, 0., 0., Some(width as f32), true, Align::default(), text);
    (laid.rows.len(), step)
}

#[test]
fn settle_keeps_fitting_panels_still_and_only_grows_non_fitting_ones() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let id_a = app.s.doc.add(ShapeKind::Box);
    let id_b = app.s.doc.add(ShapeKind::Box);
    for id in [id_a, id_b] {
        let mesh = MeshEngine::new().build(&app.s.doc.solid_of(id).unwrap());
        assert_eq!(app.s.accept_body(id, mesh), None);
    }
    app.s.set_input_rows(vec![id_a]);
    app.refresh_panels(&mut cx);

    let mut target = UiCheckTarget::new(&mut cx);
    let body = app.ui.widget(&cx, ids!(body));

    // Measure font step once.
    target.draw(&mut cx, &body, dvec2(1320., 1050.));
    let (_, row_step) = measure_rows(&mut cx, &app, "build_state", 217., "A");

    let mut total_rows = 0usize;
    let mut law3_rows = 0usize;
    let mut law4_rows = 0usize;
    let mut failed_rows = 0usize;
    let mut failures = Vec::new();
    let mut law4_moves: std::collections::BTreeMap<String, f64> = std::collections::BTreeMap::new();

    for &win_w in &WINDOW_WIDTHS {
        for shape in BODY_SHAPES {
            for outcome in SETTLE_OUTCOMES {
                total_rows += 1;
                // Switch selection to id_b and back to id_a so each cell starts with a fresh item hold.
                app.s.set_input_rows(vec![id_b]);
                app.refresh_panels(&mut cx);
                app.s.set_input_rows(vec![id_a]);
                app.refresh_panels(&mut cx);

                // Preview state: 2-row "(checking exact geometry: the exact body is still being built)"
                for slot in [ids!(size_note_slot), ids!(mass_note_slot)] {
                    app.ui.widget(&cx, slot).set_visible(&mut cx, true);
                }
                app.ui.widget(&cx, ids!(measure)).set_visible(&mut cx, true);
                app.ui.widget(&cx, ids!(mass_note)).set_visible(&mut cx, true);
                app.ui.widget(&cx, ids!(rebuild)).set_visible(&mut cx, false);
                app.ui.label(&cx, ids!(measure)).set_text(&mut cx, shape.preview.0);
                app.ui.label(&cx, ids!(body_mass)).set_text(&mut cx, shape.preview.1);
                app.ui.label(&cx, ids!(mass_note)).set_text(&mut cx, shape.preview.2);
                app.ui.label(&cx, ids!(build_state)).set_text(
                    &mut cx,
                    "(checking exact geometry: the exact body is still being built)",
                );
                for _ in 0..3 {
                    target.draw(&mut cx, &body, dvec2(win_w, 1050.));
                }
                let before_readouts: Vec<Rect> = TRACKED_READOUTS
                    .iter()
                    .map(|n| rect_of(&cx, &app, n))
                    .collect();
                let before_fields: Vec<Rect> = TRACKED_FIELDS
                    .iter()
                    .map(|n| rect_of(&cx, &app, n))
                    .collect();

                // Apply settled outcome on the SAME selected item (id_a).
                if outcome.failed {
                    for slot in [ids!(size_note_slot), ids!(mass_note_slot)] {
                        app.ui.widget(&cx, slot).set_visible(&mut cx, false);
                    }
                    app.ui.label(&cx, ids!(body_mass)).set_text(&mut cx, "");
                } else {
                    app.ui.label(&cx, ids!(measure)).set_text(&mut cx, shape.settled.0);
                    app.ui.label(&cx, ids!(body_mass)).set_text(&mut cx, shape.settled.1);
                    app.ui.label(&cx, ids!(mass_note)).set_text(&mut cx, shape.settled.2);
                }
                app.ui.widget(&cx, ids!(rebuild)).set_visible(&mut cx, outcome.rebuild);
                app.ui.label(&cx, ids!(build_state)).set_text(&mut cx, outcome.text);
                for _ in 0..3 {
                    target.draw(&mut cx, &body, dvec2(win_w, 1050.));
                }

                let after_readouts: Vec<Rect> = TRACKED_READOUTS
                    .iter()
                    .map(|n| rect_of(&cx, &app, n))
                    .collect();
                let after_fields: Vec<Rect> = TRACKED_FIELDS
                    .iter()
                    .map(|n| rect_of(&cx, &app, n))
                    .collect();

                // Determine whether build_state fits main's base slot (3 rows when !failed, 8 when failed).
                let bs_w = after_readouts[3].size.x.max(1.0);
                let (bs_rows, _) = measure_rows(&mut cx, &app, "build_state", bs_w, outcome.text);
                let bs_cap = if outcome.failed { 8 } else { 3 };
                let fits_main = shape.figures_fit_main && bs_rows <= bs_cap;

                let mut row_problems = Vec::new();
                // Check every visible settled readout is shown whole inside readouts and not overlapping below.
                let readouts_rect = rect_of(&cx, &app, "readouts");
                if !outcome.failed {
                    for (idx, (name, slot, below)) in [
                        ("measure", "size_note_slot", "body_mass"),
                        ("mass_note", "mass_note_slot", "build_state"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let r = after_readouts[if idx == 0 { 0 } else { 2 }];
                        let s = rect_of(&cx, &app, slot);
                        let b = rect_of(&cx, &app, below);
                        if r.pos.y + r.size.y > s.pos.y + s.size.y + 0.5 {
                            row_problems.push(format!("{name} clipped by {slot} ({r:?} vs {s:?})"));
                        }
                        if b.size.y > 0.0 && b.pos.y < r.pos.y + r.size.y - 0.5 {
                            row_problems.push(format!("{name} overlaps {below} ({r:?} vs {b:?})"));
                        }
                    }
                    let bm_r = after_readouts[1];
                    let bm_text = app.ui.label(&cx, ids!(body_mass)).text();
                    let (bm_rows, _) = measure_rows(&mut cx, &app, "body_mass", bm_r.size.x, &bm_text);
                    if bm_rows > 1 && bm_r.size.y < (bm_rows as f64 - 1.0) * row_step + 19.0 - 0.5 {
                        row_problems.push(format!("body_mass clipped ({bm_rows} rows in {bm_r:?})"));
                    }
                }
                if !outcome.text.is_empty() {
                    let bs_r = after_readouts[3];
                    if bs_r.pos.y + bs_r.size.y > readouts_rect.pos.y + readouts_rect.size.y + 0.5 {
                        row_problems.push(format!(
                            "build_state clipped by readouts ({bs_r:?} vs {readouts_rect:?})"
                        ));
                    }
                    let ph = after_fields[0];
                    if ph.pos.y < bs_r.pos.y + bs_r.size.y - 0.5 {
                        row_problems.push(format!("build_state overlaps position_heading ({bs_r:?} vs {ph:?})"));
                    }
                }

                if fits_main {
                    law3_rows += 1;
                    // Law 3: NO readout top and NO field below readouts may move at all.
                    if !outcome.failed {
                        for (i, name) in TRACKED_READOUTS.iter().enumerate() {
                            let dy = after_readouts[i].pos.y - before_readouts[i].pos.y;
                            if dy.abs() > 0.01 {
                                row_problems.push(format!(
                                    "law 3: readout {name} top moved by {dy:+.2} px ({:.1} -> {:.1})",
                                    before_readouts[i].pos.y, after_readouts[i].pos.y
                                ));
                            }
                        }
                    }
                    for (i, name) in TRACKED_FIELDS.iter().enumerate() {
                        let dy = after_fields[i].pos.y - before_fields[i].pos.y;
                        if dy.abs() > 0.01 {
                            row_problems.push(format!(
                                "law 3: field {name} moved by {dy:+.2} px ({:.1} -> {:.1})",
                                before_fields[i].pos.y, after_fields[i].pos.y
                            ));
                        }
                    }
                } else {
                    law4_rows += 1;
                    // Law 4: slots and fields may only grow (never jump up), and growth is by whole rows.
                    if !outcome.failed {
                        for (i, name) in TRACKED_READOUTS.iter().enumerate() {
                            let dy = after_readouts[i].pos.y - before_readouts[i].pos.y;
                            if dy < -0.01 {
                                row_problems.push(format!(
                                    "law 4: readout {name} jumped UP by {dy:+.2} px ({:.1} -> {:.1})",
                                    before_readouts[i].pos.y, after_readouts[i].pos.y
                                ));
                            }
                        }
                    }
                    for (i, name) in TRACKED_FIELDS.iter().enumerate() {
                        let dy = after_fields[i].pos.y - before_fields[i].pos.y;
                        if dy < -0.01 {
                            row_problems.push(format!(
                                "law 4: field {name} jumped UP by {dy:+.2} px ({:.1} -> {:.1})",
                                before_fields[i].pos.y, after_fields[i].pos.y
                            ));
                        } else if dy > 0.01 {
                            let rows_delta = dy / row_step;
                            if (rows_delta - rows_delta.round()).abs() > 0.05 {
                                row_problems.push(format!(
                                    "law 2: field {name} grew by {dy:+.2} px (not a whole multiple of {row_step:.2})"
                                ));
                            }
                            if i == 0 && win_w == 1320. {
                                law4_moves
                                    .entry(format!("{} | {}", shape.name, outcome.key))
                                    .or_insert(dy);
                            }
                        }
                    }
                }

                if !row_problems.is_empty() {
                    failed_rows += 1;
                    failures.push(format!(
                        "[win={win_w} | {} | {}] {}",
                        shape.name,
                        outcome.key,
                        row_problems.join("; ")
                    ));
                }
            }
        }
    }

    // Verify selection switch resets grown slots back to main's exact baseline.
    app.s.set_input_rows(vec![id_a]);
    app.refresh_panels(&mut cx);
    app.ui.label(&cx, ids!(measure)).set_text(&mut cx, BODY_SHAPES[4].preview.0);
    for _ in 0..3 {
        target.draw(&mut cx, &body, dvec2(1320., 1050.));
    }
    let grown_pos = rect_of(&cx, &app, "position_heading").pos.y;
    app.s.set_input_rows(vec![id_b]);
    app.refresh_panels(&mut cx);
    for _ in 0..3 {
        target.draw(&mut cx, &body, dvec2(1320., 1050.));
    }
    let reset_pos = rect_of(&cx, &app, "position_heading").pos.y;
    if !(grown_pos > reset_pos + row_step - 0.5) {
        failures.push(format!(
            "selection switch did not reset grown panel: grown={grown_pos:.1} reset={reset_pos:.1}"
        ));
    }

    eprintln!(
        "[settle-table] total={total_rows} (law3={law3_rows}, law4={law4_rows}), failed={failed_rows}, row_step={row_step:.2}"
    );
    for (k, dy) in &law4_moves {
        eprintln!(
            "[settle-law4-growth] {k}: +{dy:.1} px (+{} rows)",
            (dy / row_step).round() as i32
        );
    }
    assert!(
        failures.is_empty(),
        "{failed_rows} of {total_rows} settle rows failed (first 12):\n{}",
        failures.iter().take(12).cloned().collect::<Vec<_>>().join("\n")
    );
}
