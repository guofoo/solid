import sys
which, path = sys.argv[1], sys.argv[2]
s = open(path).read()
if which == "only":
    old = """        if !whole_parts && !built_on.is_empty() {
            match self.build_snapshot().delete_rows(ids, headings) {
                Ok(_) => alone = Some(format!("Delete {} only", list(&asked))),
                Err(refusal) => sentences.push(format!("{} cannot go alone: {}", list(&asked), alone_refusal(&refusal))),
            }
        }
"""
    new = """        // REVIEW AA: the rule before delete4 put back.
        let any_measured = built_on.iter().any(|id| measured.contains(id));
        let mut snapshot = self.build_snapshot();
        let left_behind = snapshot.delete_rows(ids, headings).is_ok().then(|| {
            let kept: HashSet<_> = snapshot.items.iter().map(|i| i.id).collect();
            let gone_alone: HashSet<_> = self.items.iter().map(|i| i.id).filter(|id| !kept.contains(id)).collect();
            built_on.iter().copied().filter(|&b| kept.contains(&b)
                && self.references_of(b).iter().any(|(_, other)| gone_alone.contains(other)))
                .collect::<Vec<_>>()
        });
        let repairable = |id: ItemId| self.item(id).is_some_and(|i| matches!(i.kind,
            Kind::Sketch(_) | Kind::Plane(_) | Kind::Fillet { .. } | Kind::Chamfer { .. } | Kind::Shell { .. } | Kind::Hole { .. }));
        if !whole_parts && !built_on.is_empty() && !any_measured
            && left_behind.is_some_and(|direct| direct.into_iter().all(repairable)) {
            alone = Some(format!("Delete {} only", list(&asked)));
        }
        let _ = alone_refusal;
"""
elif which == "resync":
    old = """                for &id in history.rows.keys() {
                    match self.history.row(id).and_then(|r| r.failure.clone()) {
                        Some(reason) => { self.failures.insert(id, reason); }
                        None => { self.failures.remove(&id); }
                    }
                }
"""
    new = "                // REVIEW AA: the resync taken out.\n"
assert s.count(old) == 1, which
open(path, "w").write(s.replace(old, new))
print("put back", which)
