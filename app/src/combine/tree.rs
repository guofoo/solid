use super::*;
use std::collections::HashSet;

/// What the tree says of a row's build: the one reading of the state that both the tree's row
/// and the status's health take (status1, decision N-137: "one function makes the tree's marks
/// and the health's sentences from one state").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mark {
    /// "(rolled back)": below the bar.
    RolledBack,
    /// "(suppressed)".
    Suppressed,
    /// "(waiting for X)": a failure that is not its own, the round over for its part.
    Waiting(ItemId),
    /// "(checking)": a failure not yet known to be its own.
    Checking,
    /// "(X is suppressed)": a feature repeat otherwise whole that repeats nothing because X, the
    /// nearest row of its chain below it, is switched off (seed1, N-203). A state the designer
    /// chose, as "(suppressed)" is: not health.
    Idle(ItemId),
    /// "(failed ...)".
    Failed,
    /// Its body is being built (the row's note says so).
    Building,
    /// Built: no mark of a failure, a wait or a check.
    Built,
}

/// A row of the tree as the marks read it: the part it is under (the tree's root row of the
/// part: a body's heading, or a row at the top of the tree that is not a body) and its mark.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MarkedRow {
    pub(crate) id: ItemId,
    pub(crate) part: ItemId,
    pub(crate) depth: usize,
    pub(crate) heading: bool,
    pub(crate) mark: Mark,
}

impl State {
    /// Every row of the tree, in its order, with its mark: one walk of the document.
    pub(crate) fn marked_rows(&self) -> Vec<MarkedRow> {
        #[cfg(test)]
        MARKS.with(|n| n.set(n.get() + 1));
        let rolled = self.rolled_rows();
        let mut rows = Vec::with_capacity(self.doc.items().len());
        let mut parts = self.doc.part_headings().iter();
        // Expand the stock first at the same depth. Sketches and tools follow their owner. A
        // body's rows are those of its heading's part, in the headings' order.
        for root in self.doc.roots() {
            let (root, depth) = if root.is_body() {
                let (id, _) = parts.next().expect("one heading per body");
                let root = self.doc.item(*id).unwrap();
                rows.push(MarkedRow { id: root.id, part: root.id, depth: 0, heading: true, mark: Mark::Built });
                (root, 1)
            } else { (root, 0) };
            let part = root.id;
            let mut pending = vec![(root, depth, false)];
            while let Some((item, depth, emit)) = pending.pop() {
                if !emit {
                    let mut inputs = self.doc.inputs_of(item.id).into_iter().peekable();
                    let stock = inputs.next_if(|i| i.is_body());
                    pending.extend(inputs.rev().map(|i| (i, depth + 1, false)));
                    pending.push((item, depth, true));
                    if let Some(stock) = stock { pending.push((stock, depth, false)); }
                    continue;
                }
                // An imported stock has a STEP product name but no feature history of its own.
                if depth == 1 && matches!(item.kind, Kind::Imported(_)) { continue; }
                rows.push(MarkedRow { id: item.id, part, depth, heading: false, mark: self.mark(item, &rolled) });
            }
        }
        rows
    }

    /// The mark of one row, from the state.
    fn mark(&self, item: &Item, rolled: &HashSet<ItemId>) -> Mark {
        if rolled.contains(&item.id) { return Mark::RolledBack; }
        if item.suppressed { return Mark::Suppressed; }
        if self.failures.contains_key(&item.id) {
            if let Some(cause) = self.waits_for(item) { return Mark::Waiting(cause.id); }
            // A feature that waits for a failed input is checked while the round runs.
            if self.checking_input_history(item.id) || self.input_being_built(item.id)
                || self.failed_input(item.id).is_some() { return Mark::Checking; }
            return Mark::Failed;
        }
        if let Some(off) = self.doc.repeats_nothing_for(item.id) { return Mark::Idle(off); }
        if self.feature_building(item) { Mark::Building } else { Mark::Built }
    }

    pub(crate) fn tree_rows(&self) -> Vec<ObjectRow> {
        let rolled = self.rolled_rows();
        let mut parts = self.doc.part_headings().iter();
        let selected: HashSet<_> = self.tree_selection().into_iter().collect();
        let picked: HashSet<_> = self.tool_rows().into_iter().collect();
        self.marked_rows().into_iter().map(|row| {
            let item = self.doc.item(row.id).unwrap();
            if row.heading {
                let (id, name) = parts.next().expect("one heading per body");
                let root = self.doc.item(*id).unwrap();
                return ObjectRow {
                    #[cfg(test)]
                    mark: row.mark,
                    id: root.id, name: name.clone(), depth: 0, heading: true, bar: false,
                    notice: false, build_note: None, construction: "",
                    color: root.color, visible: root.visible, visibility_box: true, rolled_back: false,
                    selected: selected.contains(&(root.id, true)), picked: picked.contains(&(root.id, true)),
                };
            }
            let depth = row.depth;
            let mut notice = false;
            ObjectRow {
                #[cfg(test)]
                mark: row.mark,
                id: item.id,
                heading: false,
                bar: self.rollback == Some(item.id),
                rolled_back: row.mark == Mark::RolledBack,
                construction: crate::fields::construction(&item.kind),
                build_note: (!rolled.contains(&item.id) && self.feature_building(item))
                    .then_some(EXACT_BUILDING)
                    .or_else(|| self.doc.revolve_notices().iter()
                        .find(|&&(id, _)| id == item.id && !rolled.contains(&id)).map(|&(_, note)| note)),
                name: (match row.mark {
                    Mark::RolledBack => format!("{} (rolled back)", item.name),
                    Mark::Suppressed => format!("{} (suppressed)", item.name),
                    Mark::Waiting(cause) => format!("{} (waiting for {})", item.name, self.doc.item(cause).map_or("", |c| c.name.as_str())),
                    Mark::Checking => format!("{} (checking)", item.name),
                    Mark::Idle(off) => format!("{} ({} is suppressed)", item.name, self.doc.item(off).map_or("", |o| o.name.as_str())),
                    Mark::Failed => {
                        let failure = &self.failures[&item.id];
                        if let Some(why) = failure.given_up() { format!("{} (failed: {why})", item.name) }
                        else if let Some((cut, _)) = self.copies_cut(item.id) { format!("{} (failed, {cut})", item.name) }
                        else { format!("{} (failed)", item.name) }
                    }
                    Mark::Building | Mark::Built => if let Some(why) = self.exact_given_up(item.id) {
                        format!("{} (not exact: {why})", item.name)
                    } else if let Kind::Hole { spec, diameter, .. } = item.kind {
                        let cut = self.copies_cut(item.id).map(|(cut, _)| cut);
                        match (spec == Default::default(), cut) {
                            (true, None) => item.name.clone(),
                            (true, Some(cut)) => format!("{} ({cut})", item.name),
                            (false, None) => format!("{} ({})", item.name, spec.description(diameter)),
                            (false, Some(cut)) => format!("{} ({}, {cut})", item.name, spec.description(diameter)),
                        }
                    } else if let Some((cut, _)) = self.copies_cut(item.id) {
                        format!("{} ({cut})", item.name)
                    } else {
                        // Keep the mark beside the button so the name people
                        // select and the name the accessibility API sees stay alike.
                        notice = self.repeat_notice(item.id).is_some()
                            || matches!(item.kind, Kind::Combine { .. }) && self.row_notice(item.id).is_some();
                        item.name.clone()
                    },
                }) + if item.is_fixed_face_sketch() { " (fixed)" } else { "" },
                notice, depth,
                color: item.color,
                visible: item.visible,
                visibility_box: depth == 0 && (item.is_body() || item.reference_plane().is_some()),
                selected: selected.contains(&(item.id, false)), picked: picked.contains(&(item.id, false)),
            }
        }).collect()
    }
}

#[cfg(test)]
thread_local! {
    /// How many walks of the document the marks have made (status1, the cost of one edit).
    pub(crate) static MARKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
