//! N-147, point 4: every other tool whose Return reads the Size field while a shape is in work
//! (`Drawing::reads_field`: the Rectangle, the Centre Rectangle and the Circle after the first
//! click, the Slot after both centres). The table is generated from the lists: the tools, the
//! field's text (nothing; sizes it reads; text it does not), the act (a click; Return) and where
//! the pointer is. Each cell is built through the tool and asserts on the shape the act made in
//! the document: its bounds against a hand figure, the preview's bounds against the made bounds,
//! the status word for word against an oracle written from the made bounds alone, and the field
//! emptied by an act that made something and kept by one that did not.
use super::*;
use solid_engine::Plane;
use solid_model::Document;

const TOOLS: [SketchTool; 4] = [SketchTool::Rectangle, SketchTool::CentreRectangle, SketchTool::Circle, SketchTool::Slot];
const FIRST: P2 = [10., 10.];
/// The Slot's other centre: the slot runs along x, so its width is its height.
const SECOND: P2 = [26., 10.];
/// One pointer in each quadrant about the first click, none on the slot's axis.
const POINTERS: [P2; 4] = [[20., 16.], [2., 4.], [16., 1.], [3., 18.]];

/// The texts by tool, and the size each makes by hand: [width, height] for a rectangle, the
/// diameter for a circle, the width for a slot; `None` for a text that makes nothing.
fn texts(tool: SketchTool) -> Vec<(&'static str, Option<[f64; 2]>)> {
    match tool {
        SketchTool::Rectangle | SketchTool::CentreRectangle => vec![
            ("", None), ("60 40", Some([60., 40.])), ("60 x 40", Some([60., 40.])), ("abc", None), ("0 40", None),
        ],
        _ => vec![("", None), ("20", Some([20.; 2])), ("0.5in", Some([12.7; 2])), ("abc", None), ("0", None)],
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
enum By {
    Click,
    Return,
    /// A click, then the second click of a double click: for these tools a click again, which
    /// begins the next shape where the first ended (on `main` too, with the field empty).
    DoubleClick,
}

struct Cell {
    status: String,
    shown: Option<[P2; 2]>,
    made: Result<[P2; 2], String>,
    field_after: String,
    returned: bool,
    /// The corners in work after the act: the next shape begun by a double click's second
    /// click, or the corners kept by a refusal.
    corners_after: usize,
}

fn act(tool: SketchTool, pointer: P2, text: &str, by: By) -> Cell {
    let mut doc = Document::new();
    let id = doc.add_sketch(Plane::Xy);
    let mut d = Drawing::default();
    d.choose(tool);
    assert_eq!(d.place(FIRST, 0.1, Placement::default()), Effect::Preview);
    if tool == SketchTool::Slot { assert_eq!(d.place(SECOND, 0.1, Placement::default()), Effect::Preview); }
    d.set_field(text);
    d.hover(pointer);
    let status = d.status();
    let shown = d.preview().outlines.iter().map(Outline::bounds).collect::<Vec<_>>();
    assert!(shown.len() <= 1);
    let effect = match by {
        By::Click | By::DoubleClick => d.place(pointer, 0.1, Placement::default()),
        By::Return => {
            // The window empties the field after a Return that made something (`size_action`).
            let effect = d.typed_with(text, false);
            if !matches!(effect, Effect::Say(_)) { d.set_field(""); }
            effect
        }
    };
    let field_after = d.field.clone();
    let made = match effect {
        Effect::Say(words) => Err(words),
        effect => {
            let message = d.commit(&mut doc, id, effect);
            let profile = doc.profile_of(id).unwrap();
            assert_eq!(profile.outlines.len(), 1, "{tool:?} {text:?}: {message}");
            Ok(profile.outlines[0].bounds())
        }
    };
    if by == By::DoubleClick {
        let second = d.double_click_line().unwrap_or_else(|| d.place(pointer, 0.1, Placement::default()));
        assert!(matches!(second, Effect::Preview | Effect::Say(_)), "{tool:?} {text:?}: {second:?}");
    }
    Cell { status, shown: shown.first().copied(), made, field_after, returned: by == By::Return, corners_after: d.corners.len() }
}

/// The status of a shape, from its made bounds alone.
fn oracle(tool: SketchTool, [[l, b], [r, t]]: [P2; 2]) -> String {
    let n = crate::fields::show_number;
    match tool {
        SketchTool::Rectangle => format!("Rectangle {} x {} mm", n(r - l), n(t - b)),
        SketchTool::CentreRectangle => format!("Centre Rectangle {} x {} mm", n(r - l), n(t - b)),
        SketchTool::Circle => format!("Circle diameter {} mm", n(r - l)),
        _ => format!("Slot width {} mm", n(t - b)),
    }
}

/// The bounds the act makes, by hand: the typed size where there is one, placed as the tool
/// places it, else the pointer's.
fn by_hand(tool: SketchTool, pointer: P2, size: Option<[f64; 2]>) -> [P2; 2] {
    let [x, y] = FIRST;
    let towards = |i: usize| if pointer[i] < FIRST[i] { -1. } else { 1. };
    match (tool, size) {
        (SketchTool::Rectangle, Some([w, h])) => {
            let far = [x + towards(0) * w, y + towards(1) * h];
            [[x.min(far[0]), y.min(far[1])], [x.max(far[0]), y.max(far[1])]]
        }
        (SketchTool::Rectangle, None) => [[x.min(pointer[0]), y.min(pointer[1])], [x.max(pointer[0]), y.max(pointer[1])]],
        (SketchTool::CentreRectangle, size) => {
            let [w, h] = size.unwrap_or([2. * (pointer[0] - x).abs(), 2. * (pointer[1] - y).abs()]);
            [[x - w / 2., y - h / 2.], [x + w / 2., y + h / 2.]]
        }
        (SketchTool::Circle, size) => {
            let r = size.map_or((pointer[0] - x).hypot(pointer[1] - y), |[d, _]| d / 2.);
            [[x - r, y - r], [x + r, y + r]]
        }
        (_, size) => {
            let half = size.map_or((pointer[1] - y).abs(), |[w, _]| w / 2.);
            [[x - half, y - half], [SECOND[0] + half, y + half]]
        }
    }
}

fn near(p: [P2; 2], q: [P2; 2]) -> bool {
    p.iter().flatten().zip(q.iter().flatten()).all(|(a, b)| (a - b).abs() < 1e-6)
}

#[test]
fn the_status_and_the_preview_are_the_shape_the_next_act_makes() {
    let mut cells = 0;
    let mut failures = Vec::new();
    for tool in TOOLS {
        for (text, size) in texts(tool) {
            let acts: &[By] = if text.is_empty() { &[By::Click, By::DoubleClick] } else { &[By::Click, By::Return, By::DoubleClick] };
            for &by in acts {
                for pointer in POINTERS {
                    cells += 1;
                    let cell = act(tool, pointer, text, by);
                    let makes = text.is_empty() || size.is_some();
                    let check = || -> Result<(), String> {
                        match &cell.made {
                            Ok(made) => {
                                if !makes { return Err(format!("made {made:?} from a text it cannot read")); }
                                let want = by_hand(tool, pointer, size);
                                if !near(*made, want) { return Err(format!("made {made:?}, by hand {want:?}")); }
                                if !cell.shown.is_some_and(|s| near(s, *made)) { return Err(format!("preview {:?}, made {made:?}", cell.shown)); }
                                let words = oracle(tool, *made);
                                if cell.status != words { return Err(format!("status {:?}, the made shape says {words:?}", cell.status)); }
                                if !cell.field_after.is_empty() { return Err(format!("the field holds {:?} after", cell.field_after)); }
                            }
                            Err(words) => {
                                if makes { return Err(format!("made nothing: {words}")); }
                                if cell.shown.is_some() { return Err(format!("a preview {:?} where the act makes nothing", cell.shown)); }
                                let said = if cell.returned { super::next::refused(words) } else { words.clone() };
                                if cell.status != said { return Err(format!("status {:?}, the act says {said:?}", cell.status)); }
                                if cell.field_after != text { return Err(format!("the field holds {:?}, not {text:?}", cell.field_after)); }
                            }
                        }
                        Ok(())
                    };
                    // After a double click: the next shape begun at the pointer where one was
                    // made; the corners kept where the act was refused.
                    let begun = if cell.made.is_ok() { 1 } else if tool == SketchTool::Slot { 2 } else { 1 };
                    let check = || check().and_then(|()| match by {
                        By::DoubleClick if cell.corners_after != begun => Err(format!("{} corners in work after the double click, not {begun}", cell.corners_after)),
                        _ => Ok(()),
                    });
                    if let Err(why) = check() {
                        failures.push(format!("{tool:?} {text:?} by {by:?} at {pointer:?}: {why}"));
                    }
                }
            }
        }
    }
    // 4 tools by 4 pointers by (a click and a double click for each of 5 texts, and Return for
    // the 4 not blank).
    assert_eq!(cells, 224);
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}

/// The tools whose Return reads no size while a shape is in work: a click there is a click,
/// whatever the field holds, and the cue is the click's.
#[test]
fn the_path_the_centreline_and_an_arc_read_no_size_and_a_click_is_a_click() {
    for (tool, arc) in [(SketchTool::Path, false), (SketchTool::Centreline, false), (SketchTool::Line, true)] {
        let mut d = Drawing::default();
        d.choose(tool);
        d.place([0., 0.], 0.1, Placement::default());
        if arc {
            d.place([10., 0.], 0.1, Placement::default());
            d.arc();
            assert!(d.arc_armed());
        }
        d.hover([20., 7.]);
        let blank = d.status();
        d.set_field("50");
        assert!(!d.reads_field(), "{tool:?}");
        assert_eq!(d.status(), blank, "{tool:?}");
        assert_ne!(d.place([20., 7.], 0.1, Placement::default()), Effect::Say("Enter a positive length, or a length and angle from the horizontal axis, such as 20 45".into()));
    }
}
