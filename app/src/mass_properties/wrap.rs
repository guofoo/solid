//! Every line Properties writes is shown whole (propswrap1, N-650, N-653).
//!
//! The table is generated from the panel's own full-width labels (checked against `layout.rs`),
//! the longest text each label can carry from the code that produces it, and three panel widths:
//! a narrow width (`200`), the panel's width in a new window and at the window's least width
//! `483` (`250`), and one wider (`360`).
use crate::*;
use solid_engine::Engine;

/// Panel widths: narrower than default, the fixed width in a new window (and at window width 483),
/// and one wider.
const PANEL_WIDTHS: [f64; 3] = [200., 250., 360.];

/// Window widths checked through `body`: the window's least width (`toolbar_wrap::LEAST`),
/// a new window's width, and one wider.
const WINDOW_WIDTHS: [f64; 3] = [483., 1320., 1600.];

/// Every full-width label inside `property_scroll` in `app/src/layout.rs`, in declaration order.
const PROPERTIES_LABELS: [&str; 18] = [
    "circular_prompt",
    "sketch_pick_help",
    "copy_help",
    "sketch_state",
    "sketch_picks",
    "legacy_row_note",
    "selection_note",
    "feature_pick_help",
    "size_heading",
    "cylinder_end_words",
    "cylinder_zero_words",
    "edges_said",
    "measure",
    "body_mass",
    "mass_note",
    "build_state",
    "position_heading",
    "density_source",
];

#[derive(Clone, Copy)]
struct Case {
    label: &'static str,
    kind: &'static str,
    text: &'static str,
    /// Optional enclosing container whose vertical bounds must contain the label.
    slot: Option<&'static str>,
    /// The next visible widget below this label (or its slot) that must not be overlapped.
    below: &'static str,
    /// Extra setup flags for labels that live inside conditional containers.
    setup: Setup,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Setup {
    /// Ordinary built body selected: `props`, `readouts`, `placement_fields`, `density_row`, `colour_row` visible.
    Body,
    /// Built body with `rebuild` button visible beside `build_state`.
    BodyRebuild,
    /// Failed body (`size_note_slot` and `mass_note_slot` hidden, `build_state` holds refusal).
    Failed,
    /// Built body with `note_row` visible (`selection_note` non-empty).
    SelectionNote,
    /// Built body with `edges_said` visible above `readouts`.
    EdgesSaid,
    /// Built body with `density_source` visible above `colour_heading`.
    DensitySource,
    /// Built body with `cylinder_end_words` and `cylinder_zero_words` visible.
    CylinderHole,
    /// Built body with `sketch_state` and `sketch_picks` visible above `note_row`.
    SketchNotes,
    /// Built body with `legacy_row_note` visible above `note_row`.
    LegacyRow,
    /// `circular_choice` panel visible.
    CircularChoice,
    /// `sketch_pick_task` panel visible.
    SketchPickTask,
    /// `sketch_pattern_fields` panel visible.
    SketchPattern,
    /// `feature_pick_panel` visible.
    FeaturePick,
}

/// The longest text forms each label can carry, from the code that produces them.
const CASES: &[Case] = &[
    // --- readouts: measure ---
    Case {
        label: "measure",
        kind: "box3 (review CW finding 3)",
        text: "about 100000000 x 120000000 x 60000000 mm, about 1600000000000000 mm3",
        slot: Some("size_note_slot"),
        below: "body_mass",
        setup: Setup::Body,
    },
    Case {
        label: "measure",
        kind: "9-digit 3-decimal sides + 16-digit about volume",
        text: "about 999999999.999 x 999999999.999 x 999999999.999 mm, about 9999999999999999 mm3",
        slot: Some("size_note_slot"),
        below: "body_mass",
        setup: Setup::Body,
    },
    Case {
        label: "measure",
        kind: "exact max-range box (99999.999 cube on main)",
        text: "99999.999 x 99999.999 x 99999.999 mm, volume 999999970000000 mm3",
        slot: Some("size_note_slot"),
        below: "body_mass",
        setup: Setup::Body,
    },
    Case {
        label: "measure",
        kind: "plain huge box (1e8 x 1.2e8 x 6e7 on main)",
        text: "about 100000000 x 120000000 x 60000000 mm, about 720000000000000000000000 mm3",
        slot: Some("size_note_slot"),
        below: "body_mass",
        setup: Setup::Body,
    },
    Case {
        label: "measure",
        kind: "sketch overlap warning (sketch_area_note)",
        text: "Two sides of the outline overlap: Extrude will refuse this sketch",
        slot: Some("size_note_slot"),
        below: "body_mass",
        setup: Setup::Body,
    },
    // --- readouts: body_mass ---
    Case {
        label: "body_mass",
        kind: "box3 mass",
        text: "Mass about 1600000000 kg",
        slot: Some("readouts"),
        below: "mass_note_slot",
        setup: Setup::Body,
    },
    Case {
        label: "body_mass",
        kind: "16-digit about mass",
        text: "Mass about 9999999999999999 kg",
        slot: Some("readouts"),
        below: "mass_note_slot",
        setup: Setup::Body,
    },
    Case {
        label: "body_mass",
        kind: "mass overflow notice",
        text: "Mass is outside the display range",
        slot: Some("readouts"),
        below: "mass_note_slot",
        setup: Setup::Body,
    },
    // --- readouts: mass_note ---
    Case {
        label: "mass_note",
        kind: "box3 area and centre",
        text: "about 62400000000000000 mm2, centre (-10000000, 60000000, 0) (approximate)",
        slot: Some("mass_note_slot"),
        below: "build_state",
        setup: Setup::Body,
    },
    Case {
        label: "mass_note",
        kind: "17-digit area + 13-digit 3-decimal signed centre on 3 axes",
        text: "about 62400000000000000 mm2, centre (-5519117041771.272, -5519117041771.272, -5519117041771.272) (approximate)",
        slot: Some("mass_note_slot"),
        below: "build_state",
        setup: Setup::Body,
    },
    Case {
        label: "mass_note",
        kind: "exact translated 99999.999 cube on main",
        text: "area 59999998800.001 mm2, centre (-123456.789, -234567.891, -345678.912)",
        slot: Some("mass_note_slot"),
        below: "build_state",
        setup: Setup::Body,
    },
    // --- readouts: build_state ---
    Case {
        label: "build_state",
        kind: "Approximation::Stuck beside Rebuild button",
        text: "approximate: the exact build did not finish in two minutes of processor time. Suppress the last feature or make it simpler (fewer copies, a smaller fillet) to get an exact body",
        slot: Some("readouts"),
        below: "placement_fields",
        setup: Setup::BodyRebuild,
    },
    Case {
        label: "build_state",
        kind: "Approximation::FinishDetail (longest kernel sentence)",
        text: "approximate: The exact kernel reports that the 3 mm chamfer does not fit: a face beside the selected edges is 0.000597 mm wide, narrower than that (a smaller size, or more material beside the edge).",
        slot: Some("readouts"),
        below: "placement_fields",
        setup: Setup::Body,
    },
    Case {
        label: "build_state",
        kind: "ShellDetail 4-row (wall thicker than round)",
        text: "approximate: a wall of 4 mm is thicker than the 3 mm round at [-19.1 -14.6 8.4] allows: its inside would turn inside out there",
        slot: Some("readouts"),
        below: "placement_fields",
        setup: Setup::Body,
    },
    Case {
        label: "build_state",
        kind: "ShellDetail 6-row (wall just over round)",
        text: "approximate: a wall of 1.2 mm is just over the 1 mm round at [39.7 0.0 39.7]: a shell cannot be built that close to a round's radius; a wall of 1 mm or less, or 1.5 mm or more, can",
        slot: Some("readouts"),
        below: "placement_fields",
        setup: Setup::Body,
    },
    Case {
        label: "build_state",
        kind: "Chamfer chain CHAMFER_AS_BEFORE (link 3 on varying angle)",
        text: "approximate: The exact kernel cannot keep this Chamfer at its size along both faces, so it is built as before: set back by less than its size where its faces meet at more than a right angle, and by more where they meet at less.",
        slot: Some("readouts"),
        below: "placement_fields",
        setup: Setup::Body,
    },
    Case {
        label: "build_state",
        kind: "Chamfer chain link 2 on shaft (General)",
        text: "approximate: The exact body was not taken (the exact kernel could not verify this shape), so the Chamfer is cut at its size in triangles on the exact body before it.",
        slot: Some("readouts"),
        below: "placement_fields",
        setup: Setup::Body,
    },
    Case {
        label: "build_state",
        kind: "Chamfer chain link 3 composed (Finish)",
        text: "approximate: The exact body was not taken (the exact finish could not be verified. Try a smaller size), so the Chamfer is built as before: set back by less than its size where its faces meet at more than a right angle, and by more where they meet at less.",
        slot: Some("readouts"),
        below: "placement_fields",
        setup: Setup::Body,
    },
    Case {
        label: "build_state",
        kind: "Chamfer chain link 2 around longest kernel FinishDetail (305 chars)",
        text: "approximate: The exact body was not taken (The exact kernel reports that the 3 mm chamfer does not fit: a face beside the selected edges is 0.000597 mm wide, narrower than that (a smaller size, or more material beside the edge)), so the Chamfer is cut at its size in triangles on the exact body before it.",
        slot: Some("readouts"),
        below: "placement_fields",
        setup: Setup::Body,
    },
    Case {
        label: "build_state",
        kind: "Chamfer chain link 2 around longest ShellDetail just-over-round (288 chars)",
        text: "approximate: The exact body was not taken (a wall of 1.2 mm is just over the 1 mm round at [39.7 0.0 39.7]: a shell cannot be built that close to a round's radius; a wall of 1 mm or less, or 1.5 mm or more, can), so the Chamfer is cut at its size in triangles on the exact body before it.",
        slot: Some("readouts"),
        below: "placement_fields",
        setup: Setup::Body,
    },
    Case {
        label: "build_state",
        kind: "Chamfer chain link 3 around longest kernel sentence (381 chars)",
        text: "approximate: The exact body was not taken (The exact kernel reports that the 3 mm chamfer does not fit: a face beside the selected edges is 0.000597 mm wide, narrower than that (a smaller size, or more material beside the edge)), so the Chamfer is built as before: set back by less than its size where its faces meet at more than a right angle, and by more where they meet at less.",
        slot: Some("readouts"),
        below: "placement_fields",
        setup: Setup::Body,
    },
    Case {
        label: "build_state",
        kind: "Approximation::Watchdog beside Rebuild button",
        text: "approximate: the exact build stopped at its elapsed time limit. Choose Rebuild in the row's menu (right button) to try again",
        slot: Some("readouts"),
        below: "placement_fields",
        setup: Setup::BodyRebuild,
    },
    Case {
        label: "build_state",
        kind: "longest engine refusal on recovered body (FinishWidth + beside + size instruction)",
        text: "The face of Extrude 1 is 0.000597 mm wide beside an edge this chamfer runs on to from the edge picked, Extrude 1 edge (Line 1 / Line 2). Two 100000000 mm chamfers need 200000000 mm. Type a smaller size",
        slot: Some("readouts"),
        below: "placement_fields",
        setup: Setup::Body,
    },
    Case {
        label: "build_state",
        kind: "longest refusal with lost_curve_order repair (failed body)",
        text: "The edge Extrude 1 edge (Line 4 / Line 5) is gone. Press Edit Sketch, click the lost curve, then press Release Reference to keep it as a sketch curve, Shift-click a new edge and press Replace Reference, or press Delete to remove it",
        slot: Some("readouts"),
        below: "placement_fields",
        setup: Setup::Failed,
    },
    Case {
        label: "build_state",
        kind: "360-char refusal naming long part and feature (review DB item 3)",
        text: "The face of Lower main structural mounting block with four counterbored clearance holes and secondary datum reference boss is 0.000597 mm wide beside an edge this fillet runs on to from the edge picked, Upper secondary hydraulic manifold mounting flange edge (Line 1 / Line 2). Two 50 mm fillets need 100 mm. Type a smaller radius",
        slot: Some("readouts"),
        below: "placement_fields",
        setup: Setup::Failed,
    },
    // --- other full-width runtime labels in property_scroll ---
    Case {
        label: "selection_note",
        kind: "combination density + separate + split notice",
        text: "Union 1 takes Mounting flange with four counterbores's density, 7.85 g/cm³; Secondary bracket's 2.7 g/cm³ is not used. The bodies do not touch. The cut leaves the part in 3 pieces that do not touch.",
        slot: Some("note_row"),
        below: "props",
        setup: Setup::SelectionNote,
    },
    Case {
        label: "selection_note",
        kind: "515-char 4-body mixed-density combination notice (review DB item 3)",
        text: "Upper main hydraulic manifold mounting flange with four counterbored clearance holes and boss takes Primary stainless mounting block with four counterbored clearance holes's density, 7.85 g/cm³; Secondary aluminium support bracket with two slotted mounting flanges's 2.7 g/cm³ is not used; Tertiary copper thermal spreader plate with recessed channel's 8.96 g/cm³ is not used; Quaternary acetal wear pad with bevelled entry edge's 1.41 g/cm³ is not used. The bodies do not touch.",
        slot: Some("note_row"),
        below: "props",
        setup: Setup::SelectionNote,
    },
    Case {
        label: "selection_note",
        kind: "unbroken long part name without spaces (review DB item 3)",
        text: "Selected UnbrokenLongPartNameWithoutSpaces_XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX",
        slot: Some("note_row"),
        below: "props",
        setup: Setup::SelectionNote,
    },
    Case {
        label: "selection_note",
        kind: "suppressed repeat notice + repair instruction",
        text: "The repeated feature, Cut 1, is suppressed: Mirror 1 makes nothing until Cut 1 is enabled. Press Use Pick, then click the replacement parallel faces. Shift-click to add a reference, then press Return or Use Pick",
        slot: Some("note_row"),
        below: "props",
        setup: Setup::SelectionNote,
    },
    Case {
        label: "edges_said",
        kind: "tangent finish run (stored_words)",
        text: "1 edge picked: Extrude 1 edge (Line 1 / top). Fillet 1 runs on from it round the edges tangent to it: 4 edges, 215.398 mm in all",
        slot: None,
        below: "readouts",
        setup: Setup::EdgesSaid,
    },
    Case {
        label: "edges_said",
        kind: "tangent finish failed (stored_words)",
        text: "1 edge picked: Extrude 1 edge (Line 1 / top). How far Fillet 1 runs on round the edges tangent to it is not known while Fillet 1 fails",
        slot: None,
        below: "readouts",
        setup: Setup::EdgesSaid,
    },
    Case {
        label: "density_source",
        kind: "188-char combination density source (review DB item 3)",
        text: "Upper main hydraulic manifold mounting flange with four counterbored clearance holes and boss's density. First body: Primary stainless mounting block with four counterbored clearance holes",
        slot: None,
        below: "colour_heading",
        setup: Setup::DensitySource,
    },
    Case {
        label: "size_heading",
        kind: "angled fixed sketch heading",
        text: "89.999° to Right, 100000000 mm from the origin; fixed, does not follow the part",
        slot: None,
        below: "param0_row",
        setup: Setup::Body,
    },
    Case {
        label: "position_heading",
        kind: "146-char part position heading (review DB item 3)",
        text: "Upper main hydraulic manifold mounting flange with four counterbored clearance holes and secondary datum reference boss on port side position (mm)",
        slot: None,
        below: "pos_x",
        setup: Setup::Body,
    },
    Case {
        label: "cylinder_end_words",
        kind: "radial hole end description",
        text: "From the top end of Cylinder 1 (the face on +Y)",
        slot: None,
        below: "cylinder_zero_words",
        setup: Setup::CylinderHole,
    },
    Case {
        label: "cylinder_zero_words",
        kind: "radial hole zero angle description",
        text: "Angle 179.999° from 0°, which is along +X of the face's maker",
        slot: None,
        below: "readouts",
        setup: Setup::CylinderHole,
    },
    Case {
        label: "sketch_state",
        kind: "under-constrained + open + axis warning",
        text: "Under-constrained: 12 degrees of freedom left. The outline is open at 2 points. The sketch crosses its revolve axis",
        slot: None,
        below: "sketch_picks",
        setup: Setup::SketchNotes,
    },
    Case {
        label: "sketch_picks",
        kind: "multiple large sketch picks",
        text: "Line 1, 141421356.237 mm overall; Point 1 at (-100000000, -100000000); Circle 1, diameter 200000000 mm",
        slot: None,
        below: "note_row",
        setup: Setup::SketchNotes,
    },
    Case {
        label: "legacy_row_note",
        kind: "static legacy row note",
        text: "This older row has no saved Count or Spacing. Its copies still follow the original.",
        slot: None,
        below: "note_row",
        setup: Setup::LegacyRow,
    },
    Case {
        label: "circular_prompt",
        kind: "263-char circular pattern axis prompt (review DB item 3)",
        text: "Circular Pattern of Upper main hydraulic manifold mounting flange with four counterbored clearance holes and secondary datum reference boss on port side: click a round face or a round edge to turn about its axis, a straight edge to turn about it, or choose X, Y or Z",
        slot: Some("circular_choice"),
        below: "cancel_circular",
        setup: Setup::CircularChoice,
    },
    Case {
        label: "sketch_pick_help",
        kind: "command-first sketch mirror prompt",
        text: "Pick curves or free-standing points to mirror, then click a centreline or sketch axis. For a drawing line, pick it last and press Return or Apply.",
        slot: Some("sketch_pick_task"),
        below: "sketch_pick_apply",
        setup: Setup::SketchPickTask,
    },
    Case {
        label: "copy_help",
        kind: "sketch ring help",
        text: "Shift-click curves or free-standing points, then the centre point. Count includes the original.",
        slot: Some("sketch_pattern_fields"),
        below: "copy_count",
        setup: Setup::SketchPattern,
    },
    Case {
        label: "feature_pick_help",
        kind: "185-char feature pick prompt with long part name (review DB item 3)",
        text: "Fillet: click the edges. Return takes every edge of Upper main hydraulic manifold mounting flange with four counterbored clearance holes and secondary datum reference boss on port side",
        slot: Some("feature_pick_panel"),
        below: "feature_pick_value",
        setup: Setup::FeaturePick,
    },
];

fn draw_panel(cx: &mut Cx, panel: &WidgetRef, size: DVec2) {
    let pass = DrawPass::new(cx);
    pass.set_size(cx, size);
    let mut list = DrawList2d::new(cx);
    for _ in 0..2 {
        let event = DrawEvent::default();
        let mut draw = CxDraw::new(cx, &event);
        let mut cx2d = Cx2d::new(&mut draw);
        cx2d.begin_pass(&pass, None);
        list.begin_always(&mut cx2d);
        cx2d.begin_root_turtle(size, Layout::flow_down());
        panel.draw_walk_all(&mut cx2d, &mut Scope::empty(), Walk::fixed(size.x, size.y));
        cx2d.end_pass_sized_turtle();
        list.end(&mut cx2d);
        cx2d.end_pass(&pass);
    }
}

fn check_label_fit(
    cx: &mut Cx,
    app: &App,
    label_name: &str,
    slot_name: Option<&str>,
    below_name: &str,
    panel_width: f64,
    kind: &str,
) -> Vec<String> {
    let mut problems = Vec::new();
    let label_id = [LiveId::from_str(label_name)];
    let label = app.ui.label(cx, &label_id);
    let rect = label.area().rect(cx);
    let text = label.text();
    let panel_rect = app.ui.widget(cx, ids!(property_scroll)).area().rect(cx);
    let content_left = panel_rect.pos.x + 10.0;
    let content_right = panel_rect.pos.x + panel_rect.size.x - 10.0;

    if rect.size.x <= 0.0 || rect.size.y <= 0.0 {
        problems.push(format!(
            "{label_name} ({kind}) at width {panel_width}: empty label rect {rect:?} for {text:?}"
        ));
        return problems;
    }

    let (laid_w, laid_h, rows, truncated, avail_w, avail_h) = {
        let inner = label.borrow().unwrap();
        let avail_w = rect.size.x.max(0.0);
        let avail_h = rect.size.y.max(0.0);
        let scale = inner.draw_text.font_scale as f64;
        let laid = inner.draw_text.layout(
            cx,
            0.,
            0.,
            Some(avail_w as f32),
            true,
            Align::default(),
            &text,
        );
        let max_row_w = laid
            .rows
            .iter()
            .map(|r| r.width_without_hanging_in_lpxs() as f64 * scale)
            .fold(0.0_f64, f64::max);
        let total_h = laid.size_in_lpxs.height as f64 * scale;
        (max_row_w, total_h, laid.rows.len(), laid.is_truncated, avail_w, avail_h)
    };

    if truncated {
        problems.push(format!(
            "{label_name} ({kind}) at width {panel_width}: text truncated ({rows} lines) for {text:?}"
        ));
    }
    if laid_w > avail_w + 0.5 {
        problems.push(format!(
            "{label_name} ({kind}) at width {panel_width}: line width {laid_w:.1} > label inner width {avail_w:.1} ({rows} lines) for {text:?}"
        ));
    }
    if laid_h > avail_h + 0.5 {
        problems.push(format!(
            "{label_name} ({kind}) at width {panel_width}: text height {laid_h:.1} > label inner height {avail_h:.1} ({rows} lines, rect {rect:?}) for {text:?}"
        ));
    }
    if rect.pos.x < content_left - 0.5 || rect.pos.x + rect.size.x > content_right + 0.5 {
        problems.push(format!(
            "{label_name} ({kind}) at width {panel_width}: label x [{:.1}, {:.1}] outside panel content [{content_left:.1}, {content_right:.1}] for {text:?}",
            rect.pos.x,
            rect.pos.x + rect.size.x
        ));
    }
    if let Some(slot) = slot_name {
        let slot_rect = app.ui.widget(cx, &[LiveId::from_str(slot)]).area().rect(cx);
        if rect.pos.y < slot_rect.pos.y - 0.5
            || rect.pos.y + rect.size.y > slot_rect.pos.y + slot_rect.size.y + 0.5
        {
            problems.push(format!(
                "{label_name} ({kind}) at width {panel_width}: label y [{:.1}, {:.1}] clipped by {slot} [{:.1}, {:.1}] ({rows} lines) for {text:?}",
                rect.pos.y,
                rect.pos.y + rect.size.y,
                slot_rect.pos.y,
                slot_rect.pos.y + slot_rect.size.y
            ));
        }
    }
    // Also check readouts bounds for every readout label (when slot wasn't already readouts).
    if matches!(label_name, "measure" | "body_mass" | "mass_note" | "build_state")
        && slot_name != Some("readouts")
    {
        let readouts_rect = app.ui.widget(cx, ids!(readouts)).area().rect(cx);
        if rect.pos.y < readouts_rect.pos.y - 0.5
            || rect.pos.y + rect.size.y > readouts_rect.pos.y + readouts_rect.size.y + 0.5
        {
            problems.push(format!(
                "{label_name} ({kind}) at width {panel_width}: label y [{:.1}, {:.1}] clipped by readouts [{:.1}, {:.1}] ({rows} lines) for {text:?}",
                rect.pos.y,
                rect.pos.y + rect.size.y,
                readouts_rect.pos.y,
                readouts_rect.pos.y + readouts_rect.size.y
            ));
        }
    }
    let below_rect = app
        .ui
        .widget(cx, &[LiveId::from_str(below_name)])
        .area()
        .rect(cx);
    if below_rect.size.y > 0.0 && below_rect.pos.y < rect.pos.y + rect.size.y - 0.5 {
        problems.push(format!(
            "{label_name} ({kind}) at width {panel_width}: bottom {:.1} overlaps {below_name} top {:.1} for {text:?}",
            rect.pos.y + rect.size.y,
            below_rect.pos.y
        ));
    }
    problems
}

/// Extract the matching `{ ... }` block starting at `open` (where `src.as_bytes()[open] == b'{'`).
fn brace_block(src: &str, open: usize) -> &str {
    let mut depth = 0i32;
    let mut end = src.len();
    for (i, c) in src[open..].char_indices() {
        if c == '{' {
            depth += 1;
        } else if c == '}' {
            depth -= 1;
            if depth == 0 {
                end = open + i + 1;
                break;
            }
        }
    }
    &src[open..end]
}

/// Extract the value token of a top-level `width:` property inside a `{ ... }` widget body
/// (brace depth 1 only, so nested child `width:` properties do not leak onto the parent).
fn top_level_width(body: &str) -> Option<&str> {
    let bytes = body.as_bytes();
    let mut depth = 0i32;
    let mut i = 0usize;
    let mut found = None;
    while i < bytes.len() {
        match bytes[i] {
            b'{' => {
                depth += 1;
                i += 1;
            }
            b'}' => {
                depth -= 1;
                i += 1;
            }
            _ if depth == 1 && body[i..].starts_with("width:") => {
                let prev_ok = i == 0
                    || !body[..i]
                        .chars()
                        .next_back()
                        .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.');
                if prev_ok {
                    let val = body[i + "width:".len()..].trim_start();
                    let tok = val
                        .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.'))
                        .next()
                        .unwrap_or("");
                    if !tok.is_empty() {
                        found = Some(tok);
                    }
                    i += "width:".len();
                } else {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    found
}

/// Every full-width text widget in `property_scroll` (`Label`, `Markdown`, `Html`, `LinkLabel`,
/// `TextFlow`, etc., or any `let` / `mod.widgets.` template declared anywhere in `app/src/`
/// inheriting from one, with `width: Fill` directly or inherited from its template chain) is in
/// `PROPERTIES_LABELS`, and every entry of `PROPERTIES_LABELS` is in `property_scroll`
/// (propsrows1 item 4, settleguard2 item 3e).
#[test]
fn every_full_width_label_in_properties_is_in_the_table() {
    let root = crate::tests::sources::root();
    let app_src = root.join("app/src");
    let app_files: Vec<std::path::PathBuf> = crate::tests::sources::rust_files()
        .into_iter()
        .filter(|p| p.starts_with(&app_src))
        .collect();
    let test_only_app = crate::tests::sources::test_only_modules(&app_files);

    // Collect every `let Name = Base{ ... }` and `mod.widgets.Name = [set_type_default() do ]Base{ ... }`
    // template across all production `.rs` files in `app/src/`.
    let mut templates: std::collections::HashMap<String, (String, Option<String>)> =
        std::collections::HashMap::new();
    let mut collect_templates = |code: &str| {
        for (marker, is_mod_widget) in [("let ", false), ("mod.widgets.", true)] {
            let mut tcursor = 0usize;
            while let Some(rel) = code[tcursor..].find(marker) {
                let at = tcursor + rel;
                let prev_ok = at == 0
                    || !code[..at]
                        .chars()
                        .next_back()
                        .is_some_and(|c| c.is_alphanumeric() || c == '_');
                tcursor = at + marker.len();
                if !prev_ok {
                    continue;
                }
                let after_marker = if is_mod_widget {
                    &code[tcursor..]
                } else {
                    code[tcursor..].trim_start()
                };
                let name = after_marker
                    .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .next()
                    .unwrap_or("");
                if name.is_empty() {
                    continue;
                }
                let after_name = after_marker[name.len()..].trim_start();
                let Some(after_eq) = after_name.strip_prefix('=') else {
                    continue;
                };
                if after_eq.starts_with('=') {
                    continue;
                }
                let mut rhs = after_eq.trim_start();
                if let Some(after_def) = rhs.strip_prefix("set_type_default()") {
                    let after_def = after_def.trim_start();
                    if let Some(after_do) = after_def.strip_prefix("do") {
                        if after_do.starts_with(char::is_whitespace) {
                            rhs = after_do.trim_start();
                        }
                    }
                }
                let base_full = rhs
                    .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.'))
                    .next()
                    .unwrap_or("");
                if base_full.is_empty() {
                    continue;
                }
                let after_base = rhs[base_full.len()..].trim_start();
                if after_base.starts_with('{') {
                    let body = brace_block(after_base, 0);
                    let base = base_full.rsplit('.').next().unwrap_or(base_full);
                    templates.insert(
                        name.to_string(),
                        (base.to_string(), top_level_width(body).map(str::to_string)),
                    );
                }
            }
        }
    };

    for path in &app_files {
        if test_only_app.contains(path) {
            continue;
        }
        let raw = std::fs::read_to_string(path).unwrap();
        let code = crate::tests::sources::code_alone(&raw);
        collect_templates(&code);
    }

    let layout = include_str!("../layout.rs");
    let full_code = crate::tests::sources::code_alone(layout);
    collect_templates(&full_code);

    let is_text_widget_base = |name: &str| {
        matches!(
            name,
            "Label"
                | "Markdown"
                | "Html"
                | "LinkLabel"
                | "TextFlow"
                | "TextFlowLink"
                | "LabelGradientX"
                | "LabelGradientY"
                | "H1"
                | "H2"
                | "H3"
                | "H4"
                | "P"
                | "Pbold"
                | "Pitalic"
                | "Pbolditalic"
        )
    };
    let is_label_kind = |start: &str| -> bool {
        let mut cur = start.rsplit('.').next().unwrap_or(start);
        for _ in 0..32 {
            if is_text_widget_base(cur) {
                return true;
            }
            let Some((base, _)) = templates.get(cur) else {
                return false;
            };
            cur = base.as_str();
        }
        false
    };
    let template_width = |start: &str| -> Option<&str> {
        let mut cur = start.rsplit('.').next().unwrap_or(start);
        for _ in 0..32 {
            let (base, w) = templates.get(cur)?;
            if let Some(w) = w.as_deref() {
                return Some(w);
            }
            cur = base.as_str();
        }
        None
    };

    let start = full_code
        .find("property_scroll := SolidView{")
        .expect("property_scroll in layout.rs");
    let open = full_code[start..].find('{').unwrap();
    let code = brace_block(&full_code[start..], open);

    // Scan every `name := Kind{ ... }` declaration across one or multiple lines (review DB note),
    // resolving `Kind` (including `mod.widgets.Kind`) through templates across `app/src/`.
    let mut found = Vec::new();
    let mut cursor = 0usize;
    while let Some(rel) = code[cursor..].find(":=") {
        let at = cursor + rel;
        let before = code[..at].trim_end();
        let name = before
            .rsplit(|c: char| !(c.is_alphanumeric() || c == '_'))
            .next()
            .unwrap_or("");
        let after = code[at + 2..].trim_start();
        let kind: &str = after
            .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.'))
            .next()
            .unwrap_or("");
        if let Some(bs) = after.find('{') {
            if after[..bs].trim() == kind {
                let decl_body = brace_block(after, bs);
                if is_label_kind(kind) {
                    let eff_width = top_level_width(decl_body).or_else(|| template_width(kind));
                    if eff_width == Some("Fill") {
                        found.push(name);
                    }
                }
            }
        }
        cursor = at + 2;
    }
    assert_eq!(
        found,
        PROPERTIES_LABELS.to_vec(),
        "full-width text widgets of property_scroll in layout.rs must match PROPERTIES_LABELS"
    );
    for label in PROPERTIES_LABELS {
        assert!(
            CASES.iter().any(|c| c.label == label),
            "PROPERTIES_LABELS entry {label} has no row in CASES"
        );
    }
}

fn prepare_app(setup: Setup) -> (Cx, App) {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let id = app.s.doc.add(ShapeKind::Box);
    app.s.set_input_rows(vec![id]);
    let mesh = MeshEngine::new().build(&app.s.doc.solid_of(id).unwrap());
    assert_eq!(app.s.accept_body(id, mesh), None);
    app.refresh_panels(&mut cx);
    // Reset all conditional widgets to a known state, then enable what `setup` needs.
    match setup {
        Setup::Body => {}
        Setup::BodyRebuild => {
            app.ui.widget(&cx, ids!(rebuild)).set_visible(&mut cx, true);
        }
        Setup::Failed => {
            for slot in [ids!(size_note_slot), ids!(mass_note_slot)] {
                app.ui.widget(&cx, slot).set_visible(&mut cx, false);
            }
            app.ui.label(&cx, ids!(body_mass)).set_text(&mut cx, "");
        }
        Setup::SelectionNote => {
            app.ui.view(&cx, ids!(note_row)).set_visible(&mut cx, true);
        }
        Setup::EdgesSaid => {
            app.ui.widget(&cx, ids!(edges_said)).set_visible(&mut cx, true);
        }
        Setup::DensitySource => {
            app.ui
                .widget(&cx, ids!(density_source))
                .set_visible(&mut cx, true);
        }
        Setup::CylinderHole => {
            app.ui
                .widget(&cx, ids!(cylinder_end_words))
                .set_visible(&mut cx, true);
            app.ui
                .widget(&cx, ids!(cylinder_zero_words))
                .set_visible(&mut cx, true);
            app.ui
                .label(&cx, ids!(cylinder_zero_words))
                .set_text(&mut cx, "Angle 0°");
        }
        Setup::SketchNotes => {
            app.ui.widget(&cx, ids!(sketch_state)).set_visible(&mut cx, true);
            app.ui.widget(&cx, ids!(sketch_picks)).set_visible(&mut cx, true);
            app.ui.label(&cx, ids!(sketch_picks)).set_text(&mut cx, "Point 1");
        }
        Setup::LegacyRow => {
            app.ui
                .widget(&cx, ids!(legacy_row_note))
                .set_visible(&mut cx, true);
        }
        Setup::CircularChoice => {
            app.ui
                .widget(&cx, ids!(circular_choice))
                .set_visible(&mut cx, true);
        }
        Setup::SketchPickTask => {
            app.ui
                .widget(&cx, ids!(sketch_pick_task))
                .set_visible(&mut cx, true);
        }
        Setup::SketchPattern => {
            app.ui
                .widget(&cx, ids!(sketch_pattern_fields))
                .set_visible(&mut cx, true);
        }
        Setup::FeaturePick => {
            app.ui
                .widget(&cx, ids!(feature_pick_panel))
                .set_visible(&mut cx, true);
        }
    }
    (cx, app)
}

#[test]
fn every_properties_label_wraps_whole_at_every_width() {
    let mut failures = Vec::new();
    let mut total_cells = 0usize;
    let mut failed_cells = 0usize;

    for case in CASES {
        for &width in &PANEL_WIDTHS {
            total_cells += 1;
            let (mut cx, app) = prepare_app(case.setup);
            let label_id = [LiveId::from_str(case.label)];
            app.ui.widget(&cx, &label_id).set_visible(&mut cx, true);
            app.ui.label(&cx, &label_id).set_text(&mut cx, case.text);
            let panel = app.ui.widget(&cx, ids!(property_scroll));
            draw_panel(&mut cx, &panel, dvec2(width, 1200.));
            let problems = check_label_fit(
                &mut cx,
                &app,
                case.label,
                case.slot,
                case.below,
                width,
                case.kind,
            );
            if problems.is_empty() {
                eprintln!(
                    "[propswrap] OK   {:20} w={:<3} | {}",
                    case.label, width as u32, case.kind
                );
            } else {
                failed_cells += 1;
                for p in &problems {
                    eprintln!("[propswrap] FAIL {p}");
                }
                failures.extend(problems);
            }
        }
    }

    // Simultaneous worst case: all four readout labels hold their longest texts at once,
    // with the Rebuild button visible beside build_state, and the panel must still scroll
    // all the way to colour_row.
    for &width in &PANEL_WIDTHS {
        total_cells += 1;
        let (mut cx, app) = prepare_app(Setup::BodyRebuild);
        app.ui.label(&cx, ids!(measure)).set_text(
            &mut cx,
            "about 999999999.999 x 999999999.999 x 999999999.999 mm, about 9999999999999999 mm3",
        );
        app.ui
            .label(&cx, ids!(body_mass))
            .set_text(&mut cx, "Mass is outside the display range");
        app.ui.label(&cx, ids!(mass_note)).set_text(
            &mut cx,
            "about 62400000000000000 mm2, centre (-5519117041771.272, -5519117041771.272, -5519117041771.272) (approximate)",
        );
        app.ui.label(&cx, ids!(build_state)).set_text(
            &mut cx,
            "approximate: the exact build did not finish in two minutes of processor time. Suppress the last feature or make it simpler (fewer copies, a smaller fillet) to get an exact body",
        );
        let panel = app.ui.widget(&cx, ids!(property_scroll));
        draw_panel(&mut cx, &panel, dvec2(width, 280.));
        let mut cell_problems = Vec::new();
        for (label, slot, below) in [
            ("measure", Some("size_note_slot"), "body_mass"),
            ("body_mass", Some("readouts"), "mass_note_slot"),
            ("mass_note", Some("mass_note_slot"), "build_state"),
            ("build_state", Some("readouts"), "placement_fields"),
        ] {
            cell_problems.extend(check_label_fit(
                &mut cx,
                &app,
                label,
                slot,
                below,
                width,
                "all four readouts longest at once",
            ));
        }
        // Check rebuild button does not overlap build_state horizontally.
        let bs = app.ui.label(&cx, ids!(build_state)).area().rect(&cx);
        let rb = app.ui.widget(&cx, ids!(rebuild)).area().rect(&cx);
        if rb.pos.x < bs.pos.x + bs.size.x - 0.5 {
            cell_problems.push(format!(
                "build_state (all four longest) at width {width}: overlaps rebuild button ({bs:?} vs {rb:?})"
            ));
        }
        // Check scrolling reaches colour_row cleanly.
        let view = panel.as_view();
        let extent = view.scroll_extent().unwrap();
        if !(extent.max().y > 0.0 && extent.max().x == 0.0) {
            cell_problems.push(format!(
                "property_scroll (all four longest) at width {width}: unexpected scroll extent {extent:?}"
            ));
        } else {
            view.set_scroll_pos(&mut cx, extent.max());
            draw_panel(&mut cx, &panel, dvec2(width, 280.));
            let last = app.ui.widget(&cx, ids!(colour_row)).area().rect(&cx);
            if !(last.pos.y >= 0.0 && last.pos.y + last.size.y <= 280.0 + 0.5) {
                cell_problems.push(format!(
                    "colour_row (all four longest) at width {width}: not reachable at scroll end ({last:?})"
                ));
            }
        }
        if cell_problems.is_empty() {
            eprintln!("[propswrap] OK   ALL_READOUTS         w={:<3}", width as u32);
        } else {
            failed_cells += 1;
            for p in &cell_problems {
                eprintln!("[propswrap] FAIL {p}");
            }
            failures.extend(cell_problems);
        }
    }

    eprintln!(
        "[propswrap] summary: {total_cells} cells ({} ok, {failed_cells} failed)",
        total_cells - failed_cells
    );
    assert!(
        failures.is_empty(),
        "{failed_cells} of {total_cells} cells failed:\n{}",
        failures.join("\n")
    );
}

#[test]
fn real_documents_wrap_whole_in_properties_across_window_widths() {
    use makepad_widgets::ui_checks::UiCheckTarget;

    // 1. box3 (review CW finding 3): 100000000 x 120000000 x 60000000 mm box shelled with 0.05 mm walls.
    let box3 = {
        let mut d = solid_model::Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(
            b,
            Shape::Box {
                width: 100_000_000.,
                height: 120_000_000.,
                depth: 60_000_000.,
            },
        );
        let s = d
            .shell_faces(
                b,
                0.05,
                vec![
                    solid_model::FacePick {
                        point: [10_000_000., 60_000_000., 10_000_000.],
                        normal: [0., 1., 0.],
                    },
                    solid_model::FacePick {
                        point: [10_000_000., -60_000_000., 10_000_000.],
                        normal: [0., -1., 0.],
                    },
                    solid_model::FacePick {
                        point: [50_000_000., -5_000_000., 10_000_000.],
                        normal: [1., 0., 0.],
                    },
                ],
            )
            .unwrap();
        d.set_position(s, [0., 60_000_000., 0.]);
        (d, s, "box3 (shelled 1e8 x 1.2e8 x 6e7)")
    };

    // 2. Plain huge box (no shell — builds approximate on main too).
    let huge_box_main = {
        let mut d = solid_model::Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(
            b,
            Shape::Box {
                width: 100_000_000.,
                height: 120_000_000.,
                depth: 60_000_000.,
            },
        );
        d.set_position(b, [-10_000_000., 60_000_000., 0.]);
        (d, b, "plain huge box (on main)")
    };

    // 3. Exact 99999.999 cube translated (builds exact on main).
    let exact_large_main = {
        let mut d = solid_model::Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(
            b,
            Shape::Box {
                width: 99_999.999,
                height: 99_999.999,
                depth: 99_999.999,
            },
        );
        d.set_position(b, [-123_456.789, -234_567.891, -345_678.912]);
        (d, b, "exact 99999.999 cube (on main)")
    };

    // 4. Ordinary 40 x 20 x 10 mm box.
    let ordinary = {
        let mut d = solid_model::Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(
            b,
            Shape::Box {
                width: 40.,
                height: 20.,
                depth: 10.,
            },
        );
        (d, b, "ordinary 40 x 20 x 10 box")
    };

    let mut failures = Vec::new();
    for (doc, id, name) in [box3, huge_box_main, exact_large_main, ordinary] {
        let mesh = MeshEngine::new()
            .build_within(
                &doc.tagged_solid_of(id).unwrap(),
                std::time::Duration::from_secs(120),
            )
            .unwrap();
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = doc;
        app.s.set_input_rows(vec![id]);
        assert_eq!(app.s.accept_body(id, Ok(mesh)), None);
        app.refresh_panels(&mut cx);
        let m_text = app.ui.label(&cx, ids!(measure)).text();
        let bm_text = app.ui.label(&cx, ids!(body_mass)).text();
        let mn_text = app.ui.label(&cx, ids!(mass_note)).text();
        let bs_text = app.ui.label(&cx, ids!(build_state)).text();
        eprintln!(
            "[propswrap-doc] {name}:\n  measure={m_text:?}\n  body_mass={bm_text:?}\n  mass_note={mn_text:?}\n  build_state={bs_text:?}"
        );
        let mut target = UiCheckTarget::new(&mut cx);
        let body = app.ui.widget(&cx, ids!(body));
        for &win_w in &WINDOW_WIDTHS {
            for _ in 0..3 {
                target.draw(&mut cx, &body, dvec2(win_w, 1050.));
            }
            let panel_rect = app.ui.widget(&cx, ids!(property_scroll)).area().rect(&cx);
            assert!(
                (panel_rect.size.x - 250.0).abs() < 0.5,
                "{name} at window width {win_w}: expected property_scroll width 250, got {}",
                panel_rect.size.x
            );
            for (label, slot, below) in [
                ("measure", Some("size_note_slot"), "body_mass"),
                ("body_mass", Some("readouts"), "mass_note_slot"),
                ("mass_note", Some("mass_note_slot"), "build_state"),
            ] {
                failures.extend(check_label_fit(
                    &mut cx,
                    &app,
                    label,
                    slot,
                    below,
                    panel_rect.size.x,
                    &format!("{name} @ win {win_w}"),
                ));
            }
            if !bs_text.is_empty() {
                failures.extend(check_label_fit(
                    &mut cx,
                    &app,
                    "build_state",
                    Some("readouts"),
                    "placement_fields",
                    panel_rect.size.x,
                    &format!("{name} @ win {win_w}"),
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "real document failures:\n{}",
        failures.join("\n")
    );
}
