//! Independent oracle for N-297. Which requests will succeed is known from
//! the fixtures. No label, file or pending flag from Save selects a rule.
use super::*;
use Case::*;
use Stage::*;
use Tool::*;

impl Case {
    pub(super) fn lands(self) -> bool {
        matches!(
            self,
            Visit(UsePick, FirstPick)
                | Face(Building)
                | Form(Hole, "placing")
                | Form(Circular, "axis" | "axis-count")
                | Submitted("fillet" | "cut" | "sweep" | "revolve" | "face" | "plane")
        )
    }

    pub(super) fn pending(self) -> bool {
        self.lands() || matches!(self, Visit(_, Building))
    }

    pub(super) fn omitted(self) -> Option<String> {
        let name = match self {
            Visit(_, Nothing | Refused | WorkerRefused)
            | Form(Fillet | Chamfer | Shell | Plane, "control")
            | Form(Hole, "body")
            | Pick(_, "empty" | "reopen")
            | Submitted("edges") => return None,
            Visit(Fillet, Building) | Submitted("fillet") => "Fillet 2",
            Visit(RevolveCut, Building) | Submitted("cut") => "Cut 1",
            Submitted("revolve") => "Revolve 1",
            Submitted("sweep") => "Sweep 1",
            Submitted("plane") => "Plane 2",
            Submitted("face") | Face(Building) => "Sketch 3",
            Face(Nothing | Refused) => return None,
            Face(_) => unreachable!(),
            Submitted(_) => unreachable!(),
            Form(Hole, "placing") => "Hole 1",
            Form(Circular, "axis" | "axis-count") => "Circular Pattern 1",
            Visit(UsePick, FirstPick) => "Sketch 1",
            Visit(Edges, FirstPick) | Panel("remove-edge" | "split" | "take-away") => "Fillet 1",
            Visit(tool, _) | Form(tool, _) => match tool {
                Cut => "Extrude Cut",
                Linear => "Linear Pattern",
                Circular => "Circular Pattern",
                RevolveCut => "Revolve Cut",
                HoleEdges => "Hole edge placement",
                _ => return Some(format!("{tool:?}")),
            },
            Panel("preselected-axis") => "Circular Pattern",
            Panel("preselected-plane") => "Mirror",
            Panel("up-to-face") => "Up to Face",
            Panel("use-edges") => "Use Pick",
            Panel("hole-draft") => "Hole position",
            Field("axis-place") => "Dimension",
            Field("edges-name") | Toolbar("edges-name") => "Round",
            Pick(cmd, _) => match cmd {
                SketchCommand::Copy(t) => return Some(format!("Sketch {t:?}")),
                SketchCommand::Fillet => "Sketch Fillet",
                SketchCommand::Part(part_sketch::Action::Convert) => "Convert",
                SketchCommand::Part(part_sketch::Action::Replace) => "Replace Edge",
                SketchCommand::Constrain(r) => return Some(format!("{r:?}")),
                _ => unreachable!(),
            },
            Panel(_) | Field(_) | Toolbar(_) | Draw(..) | Drag(_) | PointDrag => return None,
        };
        Some(name.into())
    }

    pub(super) fn check(self, s: &Observation, r: &Observation, e: &Observation) {
        let path = matches!(
            self,
            Draw(
                SketchTool::Path,
                "segment" | "arc-made" | "partial-arc" | "busy" | "held" | "tangent"
            )
        );
        let reset = match self {
            Field("bad-radius") | Toolbar("bad-radius") | Form(Fillet, "invalid") => Some(("-", "2")),
            Form(Chamfer, "invalid") => Some(("-", "1")),
            Field("end") => Some(("Through All", "Blind")),
            Field("bad-dimension") | Toolbar("bad-dimension") => Some(("-", "6")),
            _ => None,
        };
        let mut expected = s.before.replace(" delete?", "").replace(" discard?", "");
        if let Some((bad, kept)) = reset {
            expected = expected.replace(&format!("{bad:?}"), &format!("{kept:?}"));
            let unit = if matches!(self, Form(..)) { " mm" } else { "" };
            assert!(
                s.bar.contains(&format!("Kept {kept}{unit}. Saved <file>")),
                "{self:?} {}",
                s.bar
            );
        }
        if path || matches!(self, Submitted("edges")) {
            assert_eq!(s.after, r.after, "{self:?} finished hands");
            assert_ne!(s.after, s.before);
        } else {
            // The file worker's own reply is read without pumping the
            // modeling worker. Only the latter may end an earlier request.
            assert_eq!(
                if self.pending() { &s.at_press } else { &s.after },
                &expected,
                "{self:?} hands"
            );
        }
        if matches!(self, Drag(_) | PointDrag) {
            assert!(s.file.is_none());
            assert_eq!(s.bar, "Release the mouse button to save");
            return;
        }
        let bytes = s
            .file
            .as_ref()
            .unwrap_or_else(|| panic!("{self:?} did not write: {}", s.bar));
        let typed = s.typed && !matches!(self, Draw(..));
        if path || matches!(self, Submitted("edges")) {
            assert!(s.file == r.file && bytes != &s.built, "{self:?} missing change");
        } else if typed {
            let blur = run(self, PressSave::Blur);
            assert!(s.file == blur.file && s.built == blur.built, "{self:?} blur file");
        } else if !self.pending() && !matches!(self, Draw(SketchTool::Line, _)) {
            assert!(s.file == e.file, "{self:?} Escape file");
        }
        // Escape itself can keep a Line as an open path, or let a pending
        // request land. In either case Save owes the *starting* bytes.
        if !path
            && !matches!(self, Submitted("edges"))
            && (!typed || reset.is_some() || !matches!(self, Field(_) | Toolbar(_)))
        {
            assert!(bytes == &s.built, "{self:?} changed the document");
        }
        let (prefix, tail) = s
            .bar
            .split_once("Saved <file>")
            .unwrap_or_else(|| panic!("{self:?} {}", s.bar));
        assert_eq!(!prefix.is_empty(), typed || path, "{self:?} receipt: {}", s.bar);
        if path {
            assert!(prefix.starts_with("Path added"), "{self:?} {prefix}");
        }
        let words = tail.split(" => ").next().unwrap();
        if let Draw(tool, step) = self {
            let gesture = !path
                && !matches!(tool, SketchTool::Dimension | SketchTool::Pick)
                && !matches!(step, "empty" | "size-first" | "arc");
            assert_eq!(words.contains("not saved"), gesture, "{self:?} {words}");
        }
        assert_eq!(
            words.matches("not in the file").count(),
            usize::from(self.omitted().is_some()),
            "{self:?} {words}"
        );
        assert_eq!(words.contains("still being made"), self.pending(), "{self:?} {words}");
        if let Some(name) = self.omitted() {
            assert!(
                words.split("not in the file").next().unwrap().contains(&name),
                "{self:?} expected {name}: {words}"
            );
        }
    }
}
