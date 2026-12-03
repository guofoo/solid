//! Commands that collect operands before committing a sketch edit.
use super::*;
use dimensions::Command as Relation;
use sketch_copies::CopyTool;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PickCommand {
    Fillet,
    Copy(CopyTool),
    Convert,
    Trim,
    Relation(Relation),
}

#[derive(Debug)]
pub(crate) struct PickSession {
    command: PickCommand,
    revision: u64,
    trims: Vec<(solid_engine::P2, f64)>,
}

impl PickCommand {
    fn from_sketch(command: SketchCommand) -> Option<Self> {
        Some(match command {
            SketchCommand::Fillet => Self::Fillet,
            SketchCommand::Copy(tool) => Self::Copy(tool),
            SketchCommand::Tool(SketchTool::Trim) => Self::Trim,
            SketchCommand::Part(part_sketch::Action::Convert) => Self::Convert,
            SketchCommand::Constrain(r) if !matches!(r, Relation::Dimension | Relation::Fix) => Self::Relation(r),
            _ => return None,
        })
    }

    fn needs_picks(self, e: &Editor) -> bool {
        match self {
            Self::Convert => e.source_picks.is_empty(),
            Self::Fillet => !e.picked.iter().any(|pick| matches!(pick, dimensions::Pick::Point(_))),
            Self::Copy(CopyTool::Ring) => !e.picked.iter().any(|pick| matches!(pick, dimensions::Pick::Curve(_)))
                || !e.picked.iter().any(|pick| matches!(pick, dimensions::Pick::Point(_) |
                    dimensions::Pick::Datum(solid_model::SketchDatum::Origin))),
            Self::Copy(CopyTool::Mirror)
            | Self::Relation(Relation::Parallel | Relation::Perpendicular | Relation::Equal
                | Relation::Coincident | Relation::Midpoint | Relation::Tangent) => e.picked.len() < 2,
            _ => e.picked.is_empty(),
        }
    }

    fn pattern(self) -> Option<CopyTool> {
        match self {
            Self::Copy(tool @ (CopyTool::Row | CopyTool::Ring)) => Some(tool),
            _ => None,
        }
    }

    fn prompt(self) -> &'static str {
        match self {
            Self::Fillet => "Pick the corners to round. Enter a radius or use the default, then press Return or Apply.",
            Self::Copy(CopyTool::Mirror) => "Pick curves and their mirror axis or pick the mirror line last. Press Return or Apply.",
            Self::Copy(CopyTool::Offset) => "Pick the curves to offset. Enter a signed distance in Size, then press Return or Apply.",
            Self::Copy(CopyTool::Row) => "Pick curves to copy. For Line, pick the direction line last. Press Return or Apply Row.",
            Self::Copy(CopyTool::Ring) => "Pick curves to copy and one centre point. Press Return or Apply Ring.",
            Self::Convert => "Pick support edges or a face boundary to convert. Press Return or Apply.",
            Self::Trim => "Pick the pieces to trim, away from crossings. Press Return or Apply.",
            Self::Relation(Relation::Horizontal | Relation::Vertical) => "Pick one or more lines. Press Return or Apply.",
            Self::Relation(Relation::Parallel | Relation::Perpendicular) => "Pick two lines. Press Return or Apply.",
            Self::Relation(Relation::Equal) => "Pick two lines or two round curves. Press Return or Apply.",
            Self::Relation(Relation::Coincident) => "Pick two points or a point and a curve. Press Return or Apply.",
            Self::Relation(Relation::Midpoint) => "Pick a point and a line. Press Return or Apply.",
            Self::Relation(Relation::Tangent) => "Pick a line and a round curve, or two round curves. Press Return or Apply.",
            Self::Relation(_) => unreachable!(),
        }
    }
}

impl App {
    pub(super) fn begin_sketch_picks(&mut self, cx: &mut Cx, command: SketchCommand) -> bool {
        if let SketchCommand::ApplyPattern(tool) = command {
            if self.s.editor.as_ref().and_then(|e| e.pick_session.as_ref())
                .and_then(|s| s.command.pattern()) == Some(tool)
            {
                return self.apply_sketch_picks(cx);
            }
            return false;
        }
        let request = PickCommand::from_sketch(command);
        let Some(e) = &mut self.s.editor else { return false; };
        if let Some(previous) = e.pick_session.take() {
            if request == Some(previous.command) {
                e.pick_session = Some(previous);
                return self.apply_sketch_picks(cx);
            }
            e.pending_copy = None;
            e.picked.clear();
            e.source_picks.clear();
        }
        let Some(command) = request.filter(|cmd| cmd.needs_picks(e)) else { return false; };
        if command == PickCommand::Convert
            && self.s.part_sketches.get(&e.id).is_none_or(|s| s.edges.is_empty())
            && !self.s.nested_builds.pending.contains(&e.id) {
            return false;
        }
        self.ui.solid_viewport(cx, ids!(viewport)).end_press(cx);
        e.choosing_reference = false;
        e.drawing.choose(if command == PickCommand::Trim { SketchTool::Trim } else { SketchTool::Pick });
        if command != PickCommand::Convert { e.source_picks.clear(); }
        if command == PickCommand::Fillet {
            e.picked.retain(|pick| matches!(pick, dimensions::Pick::Point(_)));
        }
        e.pending_copy = None;
        e.pick_session = Some(PickSession { command, revision: self.s.doc.revision(), trims: Vec::new() });
        if let Some(tool) = command.pattern() {
            self.open_sketch_copy(cx, tool, None);
        }
        self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        self.status(cx, command.prompt());
        self.document_changed(cx);
        true
    }

    pub(crate) fn apply_sketch_picks(&mut self, cx: &mut Cx) -> bool {
        let Some(session) = self.s.editor.as_mut().and_then(|e| e.pick_session.take()) else { return false; };
        let revision = self.s.doc.revision();
        if session.revision != revision {
            let e = self.s.editor.as_mut().unwrap();
            e.pending_copy = None;
            e.picked.clear();
            e.source_picks.clear();
            e.drawing.choose(SketchTool::Pick);
            self.status(cx, "The sketch changed. Start the command and pick its geometry again.");
            self.document_changed(cx);
            return true;
        }
        let size = self.ui.text_input(cx, ids!(sketch_size)).text();
        let message = match session.command {
            PickCommand::Fillet => self.s.sketch_fillet(&size),
            PickCommand::Copy(tool) if session.command.pattern().is_some() => self.apply_pattern_fields(cx, tool, true),
            PickCommand::Copy(tool) => self.s.copy_sketch_picks(tool, &size),
            PickCommand::Convert => self.s.part_command(part_sketch::Action::Convert),
            PickCommand::Trim => self.s.trim_pieces(&session.trims),
            PickCommand::Relation(relation) => self.s.constrain_picked(relation),
        };
        let e = self.s.editor.as_mut().unwrap();
        if self.s.doc.revision() == revision {
            if session.command.pattern().is_none() { e.pending_copy = None; }
            self.status(cx, &format!("{}. {}", message.trim_end_matches('.'), session.command.prompt()));
            self.s.editor.as_mut().unwrap().pick_session = Some(session);
            return true;
        }
        if session.command == PickCommand::Trim {
            e.picked.clear();
            e.drawing.choose(SketchTool::Pick);
        }
        self.ui.text_input(cx, ids!(sketch_size)).set_text(cx, "");
        self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        self.status(cx, &message);
        self.document_changed(cx);
        true
    }

    pub(crate) fn cancel_sketch_picks(&mut self, cx: &mut Cx) -> bool {
        let Some(e) = self.s.editor.as_mut() else { return false; };
        if e.pick_session.take().is_none() { return false; }
        e.pending_copy = None;
        e.picked.clear();
        e.source_picks.clear();
        e.drawing.choose(SketchTool::Pick);
        self.ui.text_input(cx, ids!(sketch_size)).set_text(cx, "");
        self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        self.status(cx, "Sketch command cancelled");
        self.document_changed(cx);
        true
    }

    pub(super) fn sync_pick_command(&self, cx: &mut Cx) {
        let command = self.s.editor.as_ref().and_then(|e| e.pick_session.as_ref()).map(|s| s.command);
        let panel = command.filter(|cmd| cmd.pattern().is_none());
        self.ui.widget(cx, ids!(sketch_pick_task)).set_visible(cx, panel.is_some());
        if let Some(cmd) = panel {
            self.ui.label(cx, ids!(sketch_pick_help)).set_text(cx, cmd.prompt());
        }
        if command == Some(PickCommand::Fillet) {
            self.ui.label(cx, ids!(sketch_size_label)).set_text(cx, "Radius");
        }
    }

    pub(super) fn stage_trim(&mut self, at: solid_engine::P2, reach: f64) -> Option<String> {
        let e = self.s.editor.as_ref()?;
        e.pick_session.as_ref().filter(|s| s.command == PickCommand::Trim)?;
        let g = self.s.display_geometry(e.id).unwrap();
        let sk = features::sketch(&self.s.doc, e.id).unwrap();
        let curve = match sketch_trim::trim_hit(sk, &g, at, reach) {
            Ok(curve) => curve,
            Err(reason) => return Some(reason.into()),
        };
        let e = self.s.editor.as_mut().unwrap();
        let session = e.pick_session.as_mut().unwrap();
        session.trims.push((at, reach));
        let pick = dimensions::Pick::Curve(curve);
        if !e.picked.contains(&pick) { e.picked.push(pick); }
        Some(format!("{} trim picks. Press Return or Apply to trim.", session.trims.len()))
    }
}

impl Editor {
    pub(crate) fn gathering_picks(&self) -> bool {
        self.pick_session.is_some()
    }

    pub(crate) fn gathering_support(&self) -> bool {
        self.pick_session.as_ref().is_some_and(|s| s.command == PickCommand::Convert)
    }

    pub(crate) fn pick_progress(&self, message: String) -> String {
        let Some(session) = &self.pick_session else { return message; };
        format!("{}. {}", message.trim_end_matches('.'), session.command.prompt())
    }
}

#[cfg(test)]
mod tests;
