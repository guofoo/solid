use super::*;
use crate::parts::{ReboundPicks, UPDATING_PICK};

impl ReboundPicks {
    pub(super) fn apply(&self, value: &mut crate::selection::Selection, id: ItemId) -> bool {
        value.rebind_order(id, self);
        let mut seen = std::collections::HashSet::new();
        let mut lost = false;
        value.picks.retain_mut(|p| {
            if p.body != id { return true }
            if let Some(hit) = self.before.iter().position(|before| before == p).and_then(|i| self.after[i]) {
                *p = hit;
                seen.insert(hit.part)
            } else { lost = true; false }
        });
        if lost { value.part_owners.insert(id); }
        lost
    }
}

struct Pick {
    hit: PickedPart,
    owner: ItemId,
    surface: Surface,
    updating: bool,
}

impl State {
    fn resolve_pick(&self, hit: PickedPart) -> Result<Pick, &'static str> {
        let words = self.part_words(&hit)?;
        let surface = self.surface_binding(&hit, words);
        let updating = !self.bodies[&hit.body].current && !self.failures.contains_key(&hit.body);
        Ok(Pick { hit, owner: hit.body, surface, updating })
    }

    pub(crate) fn select_part(&mut self, hit: Option<PickedPart>, additive: bool) -> String {
        self.start_part_gesture();
        let pick = match hit.map(|hit| self.resolve_pick(hit)).transpose() { Ok(p) => p, Err(e) => return e.into() };
        let removed = self.chosen.apply_part(pick, additive);
        self.part_gesture_status(removed)
    }

    pub(crate) fn take_tool_part(&mut self, hit: Option<PickedPart>, additive: bool) -> String {
        self.start_part_gesture();
        let mut pick = match hit.map(|hit| self.resolve_pick(hit)).transpose() { Ok(p) => p, Err(e) => return e.into() };
        if self.repairing() {
            let fixed = self.repair_view.is_some_and(|id| self.inputs().rows() == [id] && self.doc.item(id).is_some_and(|i| i.is_fixed_face_sketch()));
            if fixed && !hit.is_some_and(|h| matches!(h.part, Part::Face(_))) {
                self.set_tool_parts(Vec::new());
                return "Click the new named flat face".into();
            }
            if let Some(p) = &mut pick {
                let sketch = self.sketch_pick_target.filter(|&id| self.inputs().rows() == [id] && matches!(p.hit.part, Part::Face(_))
                    && (!additive || self.doc.item(id).is_some_and(|i| i.reference_plane().is_some())));
                p.owner = sketch.or(self.repair_view.filter(|_| self.repair_input() == Some(p.hit.body))).unwrap_or(p.hit.body);
            }
        }
        let Some(visit) = &mut self.visit else { return "The tool has ended".into() };
        let outcome = visit.operands.apply_part(pick, additive);
        self.part_gesture_status(outcome)
    }

    fn start_part_gesture(&mut self) {
        self.hole_draft = None;
        self.pick_intent += 1;
        self.lit_feature = None;
    }

    fn part_gesture_status(&self, outcome: PartOutcome) -> String {
        match outcome {
            PartOutcome::Updating => UPDATING_PICK.into(),
            PartOutcome::Picked => self.gesture_status(),
            PartOutcome::Removed(words) => {
                let removed = format!("Removed {words} from the {}", if self.visit.is_some() { "picks" } else { "selection" });
                if self.inputs().rows().is_empty() { removed } else { format!("{removed}. {}", self.picked_status()) }
            }
        }
    }
}

enum PartOutcome { Picked, Updating, Removed(String) }

impl Selection {
    fn apply_part(&mut self, pick: Option<Pick>, additive: bool) -> PartOutcome {
        if !additive { *self = Self::default(); }
        let Some(Pick { hit, owner, surface, updating }) = pick else {
            self.picks.clear();
            self.sync_order();
            return PartOutcome::Picked;
        };
        if let Some(at) = self.picks.iter().position(|p| (p.body, p.part) == (hit.body, hit.part)) {
            self.picks.remove(at);
            self.surfaces.remove(&(hit.body, hit.part));
            if self.part_owners.contains(&owner) && !self.picks.iter().any(|p| p.body == hit.body) {
                self.part_owners.remove(&owner);
                self.selection.retain(|&id| id != owner);
            }
            self.sync_order();
            return PartOutcome::Removed(surface.words);
        }
        if !self.selection.contains(&owner) {
            self.part_owners.insert(owner);
            self.selection.push(owner);
        }
        self.surfaces.insert((hit.body, hit.part), surface);
        self.picks.push(hit);
        self.sync_order();
        if updating { PartOutcome::Updating } else { PartOutcome::Picked }
    }
}
