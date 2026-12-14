//! The toolbar, including aliases in the sketch strip, the separate relation
//! loop and the key dispatcher. A new entry needs classification here.
use super::*;

fn drawing(out: &mut Vec<Case>, tool: SketchTool) {
    use SketchTool::*;
    let steps: &[&str] = match tool {
        Line => &[
            "empty",
            "first",
            "size-first",
            "typed",
            "invalid",
            "segment",
            "closable",
            "typed-close",
            "tangent",
            "arc-made",
        ],
        Path => &[
            "empty",
            "first",
            "segment",
            "arc-end",
            "arc-through",
            "arc-made",
            "partial-arc",
            "refused",
            "busy",
            "held",
            "tangent",
        ],
        Rectangle | CentreRectangle | Circle => &["empty", "first", "size-first", "typed"],
        Slot => &["empty", "first", "centres", "size-first", "typed"],
        Centreline => &["empty", "first"],
        Pick => &["empty", "selected", "size"],
        Dimension => &["empty", "first"],
        Point | Trim => &["empty"],
    };
    out.extend(steps.iter().map(|step| Case::Draw(tool, step)));
}

fn picks(out: &mut Vec<Case>, cmd: SketchCommand) {
    use Relation::*;
    let steps: &[&str] = match cmd {
        SketchCommand::Constrain(r) => match r {
            Dimension => return drawing(out, SketchTool::Dimension),
            Fix => &["empty"],
            Tangent => &["empty", "one", "round", "point", "point-line"],
            Horizontal | Vertical => &["empty", "point"],
            Coincident | Midpoint => &["empty", "point", "one"],
            Equal => &["empty", "one", "round"],
            Parallel | Perpendicular => &["empty", "one"],
        },
        SketchCommand::Fillet => &["empty", "size"],
        SketchCommand::Part(part_sketch::Action::Convert) => &["empty", "source"],
        SketchCommand::Part(part_sketch::Action::Replace) => &["waiting"],
        SketchCommand::Copy(tool) => match tool {
            CopyTool::Offset => &["empty", "size", "one", "selected", "typed"],
            CopyTool::Mirror => &["empty", "one", "ready"],
            CopyTool::Row => &[
                "empty",
                "count-first",
                "ready",
                "selected",
                "count",
                "spacing",
                "direction",
                "grid-count",
                "grid",
                "reopen",
                "edit",
            ],
            CopyTool::Ring => &[
                "empty",
                "count-first",
                "one",
                "centre",
                "ready",
                "selected",
                "count",
                "reopen",
                "edit",
            ],
        },
        _ => unreachable!(),
    };
    out.extend(steps.iter().map(|step| Case::Pick(cmd, step)));
}

fn feature(out: &mut Vec<Case>, tool: Tool) {
    use Tool::*;
    for &step in stages(tool) {
        out.push(Case::Visit(tool, step));
    }
    if controls(tool).len() > 1 {
        assert_eq!(controls(tool).len(), 2);
        out.push(Case::Form(tool, "control"));
    }
    let forms: &[&str] = match tool {
        Fillet | Chamfer => &["body", "value-first", "value", "two", "invalid"],
        Shell => &["body", "value-first", "value", "two"],
        Linear | Circular => &["value-first", "value", "count", "axis", "axis-count"],
        Mirror => &["value-first", "value", "plane"],
        Cut | Rib => &["value-first", "body", "ready", "value"],
        Sweep | Loft => &["ready", "in-sketch", "ready-in-sketch"],
        Hole => &["body", "in-sketch", "placing"],
        Plane | Revolve | RevolveCut | HoleEdges | UsePick | Edges => &[],
    };
    out.extend(forms.iter().map(|step| Case::Form(tool, step)));
}

pub(super) fn cases() -> Vec<Case> {
    let mut out = Vec::new();
    let mut visits = Vec::new();
    let mut commands = std::collections::BTreeSet::new();
    let mut add = |cmd| {
        if !commands.insert(format!("{cmd:?}")) {
            return;
        }
        if let Some(p) = FeaturePicker::from_command(cmd) {
            // A single valid click submits Sketch on Face immediately.
            if p == FeaturePicker::Finish(Finish::SketchOnFace) {
                out.extend([Stage::Nothing, Stage::Refused, Stage::Building].map(Case::Face));
                return;
            }
            visits.push(of(p));
            return;
        }
        match cmd {
            Command::Plane => visits.push(Tool::Plane),
            Command::EditEdges => visits.push(Tool::Edges),
            Command::UsePick => visits.push(Tool::UsePick),
            Command::Tool(mode) => match mode {
                Mode::Move | Mode::Rotate => {
                    out.push(Case::Panel(if mode == Mode::Move { "move" } else { "rotate" }));
                    out.push(Case::Drag(mode));
                }
                Mode::Measure => out.extend(["measure", "measure-one", "measure-two"].map(Case::Panel)),
                Mode::Select => out.push(Case::Panel("select")),
            },
            Command::Section => {
                out.extend(["section", "section-face", "section-value", "section-drag"].map(Case::Panel))
            }
            Command::Delete => out.push(Case::Panel("delete")),
            Command::Sketch(c) => match c {
                SketchCommand::Tool(t) => drawing(&mut out, t),
                SketchCommand::Arc => {
                    out.extend(["arc", "arc-end", "arc-through"].map(|step| Case::Draw(SketchTool::Line, step)))
                }
                SketchCommand::Copy(_)
                | SketchCommand::Fillet
                | SketchCommand::Constrain(_)
                | SketchCommand::Part(part_sketch::Action::Convert | part_sketch::Action::Replace) => {
                    picks(&mut out, c)
                }
                // New and Edit land in Line and Pick. Release and Apply edit immediately.
                SketchCommand::New(_)
                | SketchCommand::Edit
                | SketchCommand::Finish
                | SketchCommand::ApplyPattern(_)
                | SketchCommand::Part(part_sketch::Action::Release)
                | SketchCommand::Feature(Feature::Extrude) => {}
                SketchCommand::Sections(_) | SketchCommand::Feature(_) => panic!("new picker {cmd:?}"),
            },
            // Immediate edits, a refusal, an answer or a view change. The
            // resulting row's fields are inventoried independently below.
            Command::Finish(Finish::SketchOnFace)
            | Command::Discard(_)
            | Command::Save
            | Command::SaveAs
            | Command::ExportStl
            | Command::ExportStep
            | Command::Undo
            | Command::Redo
            | Command::Add(_)
            | Command::Combine(_)
            | Command::Suppress(_)
            | Command::RemoveFeature
            | Command::Rebuild(_)
            | Command::RebuildSelected
            | Command::RollBack
            | Command::RollForward
            | Command::Duplicate
            | Command::DeletePart
            | Command::AnswerDelete(_)
            | Command::FinishEdges
            | Command::CancelEdges
            | Command::TakeAwayLostEdge
            | Command::SelectAll
            | Command::Visibility(..)
            | Command::Colour(..)
            | Command::Pick(..)
            | Command::PickHeading(..)
            | Command::Part(..)
            | Command::Display(_)
            | Command::Fit
            | Command::View(_)
            | Command::Perspective => {}
            Command::Finish(_) | Command::Pattern(_) => panic!("unclassified {cmd:?}"),
        }
    };
    assert_eq!(App::TOOLBAR_COMMANDS.len(), 88);
    for &(_, cmd) in App::TOOLBAR_COMMANDS {
        add(cmd);
    }
    let mut keys = std::collections::BTreeSet::new();
    for logo in [false, true] {
        for control in [false, true] {
            for shift in [false, true] {
                for alt in [false, true] {
                    let mods = KeyModifiers {
                        logo,
                        control,
                        shift,
                        alt,
                        ..Default::default()
                    };
                    for code in (0..KeyCode::Unknown.to_index()).map(KeyCode::from_index) {
                        if let Some(cmd) = crate::commands::shortcut(code, mods, false) {
                            keys.insert(format!("{code:?}"));
                            add(cmd);
                        }
                    }
                }
            }
        }
    }
    assert_eq!(
        keys.into_iter().collect::<Vec<_>>(),
        [
            "Backspace",
            "Delete",
            "Escape",
            "KeyA",
            "KeyB",
            "KeyD",
            "KeyE",
            "KeyF",
            "KeyN",
            "KeyO",
            "KeyQ",
            "KeyS",
            "KeyW",
            "KeyY",
            "KeyZ"
        ]
    );
    use Relation::*;
    assert_eq!(include_str!("../../../actions.rs").matches("), Relation::").count(), 10);
    for r in [
        Horizontal,
        Vertical,
        Parallel,
        Perpendicular,
        Tangent,
        Equal,
        Coincident,
        Fix,
        Dimension,
        Midpoint,
    ] {
        assert!(include_str!("../../../actions.rs").contains(&format!("Relation::{r:?})")));
        add(Command::Sketch(SketchCommand::Constrain(r)));
    }
    // A in the sketch goes through Arc outside shortcut(). Hole's edge
    // button and the end condition menu are property actions.
    visits.push(Tool::HoleEdges);
    assert_eq!(visits.len(), TOOLS.len());
    for tool in TOOLS {
        assert!(visits.contains(&tool));
        feature(&mut out, tool);
    }
    out.push(Case::PointDrag);
    out.extend(
        [
            "preselected-axis",
            "preselected-plane",
            "discard",
            "remove-edge",
            "up-to-face",
            "use-edges",
            "split",
            "take-away",
            "inspect",
            "hole-draft",
        ]
        .map(Case::Panel),
    );
    out.extend(
        [
            "sphere",
            "radius",
            "bad-radius",
            "name",
            "part-name",
            "position",
            "rotation",
            "density",
            "driving",
            "axis-place",
            "axis",
            "round",
            "large-dimension",
            "through",
            "end",
            "outline",
            "point",
            "dimension",
            "bad-dimension",
            "hole-x",
            "edges-name",
        ]
        .map(Case::Field),
    );
    out.extend(["sphere", "bad-radius", "bad-dimension", "edges-name"].map(Case::Toolbar));
    out.extend(["fillet", "edges", "cut", "revolve", "sweep", "plane", "face"].map(Case::Submitted));
    out
}
