//! An exact worker may observe point-only and end-qualified finish picks from the file as opened.
//! Only an authored edit copies those answers into items and their undo history.
use super::*;

fn slots(kind: &Kind) -> usize {
    match kind {
        Kind::Fillet {edges,..} | Kind::Chamfer {edges,..} => edges.len(),
        Kind::Shell {open,..} => open.len(),
        Kind::Hole {sketch:None, radial:None,..} => 1,
        _ => 0,
    }
}

fn same_picks(a: &Kind, b: &Kind) -> bool {
    match (a,b) {
        (Kind::Fillet {source:s, edges:p,..}, Kind::Fillet {source:t, edges:q,..}) |
        (Kind::Chamfer {source:s, edges:p,..}, Kind::Chamfer {source:t, edges:q,..}) => s==t && p==q,
        (Kind::Shell {source:s, open:p,..}, Kind::Shell {source:t, open:q,..}) => s==t && p==q,
        (Kind::Hole {source:s, at:p, sketch:None, radial:None,..}, Kind::Hole {source:t, at:q, sketch:None, radial:None,..}) => s==t && p==q,
        _ => false,
    }
}

impl Document {
    pub(crate) fn observe_file_picks(&mut self) {
        if !self.open_notes.is_empty() { return; }
        self.legacy_picks = self.items.iter().filter(|item| {
            let n = slots(&item.kind);
            let finish = matches!(item.kind, Kind::Fillet {..} | Kind::Chamfer {..});
            n > 0 && item.pick_names.len() <= n && (0..n).any(|i| {
                item.pick_names.get(i).and_then(Option::as_ref)
                    .is_none_or(|name| finish && name.may_need_split_marker())
            })
        }).map(|i| (i.id, solid_engine::LegacyPicks::default())).collect();
    }

    pub(super) fn adopt_observed_picks(&mut self) -> bool {
        let mut adopted = false;
        for (id, observation) in std::mem::take(&mut self.legacy_picks) {
            let Some(names) = observation.names() else { continue };
            let Some(&at) = self.index.locations.get(&id) else { continue };
            let item = &mut self.items[at];
            let before = self.group_start.as_ref().or_else(|| self.undo.back());
            let Some(original) = before.and_then(|step| step.items.iter().find(|i| i.id == id)) else { continue };
            if !same_picks(&original.kind, &item.kind) || original.pick_names != item.pick_names
                || names.len() != slots(&item.kind) { continue; }
            for (slot, name) in names.iter().enumerate() {
                let Some(n) = name else { continue };
                if let Some(saved) = item.pick_names.get_mut(slot).and_then(Option::as_mut) {
                    if n.split_junction && saved.may_need_split_marker() && saved.faces == n.faces && saved.ends == n.ends {
                        saved.split_junction = true;
                        adopted = true;
                    }
                } else {
                    item.pick_names.resize(names.len(), None);
                    item.pick_names[slot] = Some(n.clone());
                    adopted = true;
                }
            }
        }
        adopted
    }
}
