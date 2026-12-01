//! Build sketch features before inserting them in the live document.
use super::*;
use solid_engine::{Built, Job, Solid};
use solid_model::Kind;
use solid_viewport::math::{cross, dot, sub};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Sections {
    Sweep,
    Loft,
}

pub(super) struct Pending {
    revision: u64,
    selected: Vec<ItemId>,
    // Worker body keys index these candidates, in preferred order.
    candidates: Vec<Kind>,
}

impl Pending {
    pub(super) fn current(&self, s: &State) -> bool {
        self.revision == s.doc.revision()
            && self.selected == s.selection
            && s.editor.is_none()
            && s.drag.is_none()
    }
}

fn sweep(doc: &Document, profile: ItemId, path: ItemId) -> Result<(Kind, Solid), String> {
    let section = doc
        .section(profile)
        .filter(|s| !s.profile.outlines.is_empty())
        .ok_or("Sweep needs a profile with a closed outline.")?;
    let rail = doc.rail(path)?;
    Ok((
        Kind::Sweep { profile, path },
        Solid::Sweep {
            profile: Box::new(section),
            path: Box::new(rail),
        },
    ))
}

fn loft(doc: &Document, selected: &[ItemId]) -> (Kind, Solid) {
    // Root sketches use their own placement. Orient the ordering axis before sorting.
    let frame = features::sketch_plane(
        features::world_matrix(doc, selected[0]),
        features::sketch(doc, selected[0]).unwrap().plane,
    );
    let normal = cross(frame.u, frame.v);
    let mut sections: Vec<_> = selected
        .iter()
        .map(|&id| {
            let section = doc.section(id).unwrap();
            (
                dot(sub(section.frame.position, frame.origin), normal),
                id,
                section,
            )
        })
        .collect();
    sections.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (ids, profiles) = sections.into_iter().map(|(_, id, section)| (id, section)).unzip();
    (Kind::Loft { sections: ids }, Solid::Loft { sections: profiles })
}

pub(super) fn description(doc: &Document, kind: &Kind) -> String {
    let name = |id| doc.item(id).unwrap().name.as_str();
    match kind {
        Kind::Sweep { profile, path } => format!("{} along {}", name(*profile), name(*path)),
        Kind::Loft { sections } => format!(
            "{} sections: {}",
            sections.len(),
            sections.iter().map(|&id| name(id)).collect::<Vec<_>>().join(", ")
        ),
        _ => unreachable!(),
    }
}

impl State {
    pub(super) fn section_job(&mut self, command: Sections) -> Result<Job, String> {
        self.pending_sections = None;
        if self.editor.is_some() {
            return Err("Finish the sketch first".into());
        }
        if self.doc.remaining_item_ids() == 0 {
            return Err("There are not enough item ids for this edit".into());
        }
        let mut roots: HashSet<_> = self
            .doc
            .roots()
            .into_iter()
            .filter(|i| !i.is_body())
            .map(|i| i.id)
            .collect();
        if !self.selection.iter().all(|id| roots.remove(id)) {
            return Err("Choose distinct root sketches for this feature.".into());
        }
        let candidates = match command {
            Sections::Sweep => {
                let &[a, b] = self.selection.as_slice() else {
                    return Err("Select two root sketches: a closed profile and a path".into());
                };
                match (sweep(&self.doc, a, b), sweep(&self.doc, b, a)) {
                    (Ok(first), Ok(other)) => vec![first, other],
                    (Ok(only), _) | (_, Ok(only)) => vec![only],
                    (Err(first), Err(other)) => {
                        return Err(
                            if features::sketch(&self.doc, a).unwrap().outlines.is_empty()
                                && !features::sketch(&self.doc, b).unwrap().outlines.is_empty()
                            {
                                other
                            } else {
                                first
                            },
                        );
                    }
                }
            }
            Sections::Loft => {
                if self.selection.len() < 2 {
                    return Err("Loft needs at least two sections.".into());
                }
                vec![loft(&self.doc, &self.selection)]
            }
        };
        let (kinds, bodies): (Vec<_>, Vec<_>) = candidates
            .into_iter()
            .enumerate()
            .map(|(i, (kind, solid))| (kind, (i as u64, solid)))
            .unzip();
        self.pending_sections = Some(Pending {
            revision: self.doc.revision(),
            selected: self.selection.clone(),
            candidates: kinds,
        });
        self.section_request += 1;
        Ok(Job {
            revision: self.section_request,
            bodies,
        })
    }

    pub(super) fn start_sections(&mut self, command: Sections) -> String {
        match self.section_job(command) {
            Ok(job) => {
                self.section_worker.get_or_insert_with(build_worker).submit(job);
                format!("Building {command:?}")
            }
            Err(reason) => reason,
        }
    }

    pub(super) fn finish_section(&mut self, reply: Built) -> Option<String> {
        if reply.revision != self.section_request {
            return None;
        }
        let pending = self.pending_sections.take()?;
        if !pending.current(self) {
            return None;
        }
        let mut first_error = None;
        for (i, result) in reply.bodies {
            let mesh = match result {
                Ok(mesh) => mesh,
                Err(error) => {
                    first_error.get_or_insert(error.message);
                    continue;
                }
            };
            let kind = pending.candidates.get(i as usize)?;
            let result = match kind {
                Kind::Sweep { profile, path } => self.doc.sweep(*profile, *path),
                Kind::Loft { sections } => self.doc.loft(sections),
                _ => unreachable!(),
            };
            let id = match result {
                Ok(id) => id,
                Err(reason) => return Some(reason),
            };
            self.selection = vec![id];
            self.picks.clear();
            self.added.push(id);
            self.accept_body(id, Ok(mesh));
            return Some(format!(
                "{}: {}",
                self.doc.item(id)?.name,
                description(&self.doc, kind)
            ));
        }
        first_error
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod draft_tests;
