//! Build sketch features before inserting them in the live document.
use super::*;
use solid_engine::{Built, Job, Solid};
use solid_model::Kind;
use solid_viewport::math::{cross, dot, sub};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Sections {
    Sweep,
    Loft,
    Rib,
}

pub(super) struct Pending {
    pub(super) command: Sections,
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
        doc.section_candidate(&[profile,path],Solid::Sweep {
            profile: Box::new(section),
            path: Box::new(rail),
        }),
    ))
}

fn loft(state: &State, selected: &[ItemId]) -> (Kind, Solid) {
    let doc=&state.doc;
    // Root sketches use their own placement. Orient the ordering axis before sorting.
    let frame = features::sketch_plane(
        state.sketch_matrix(selected[0]),
        features::sketch(doc, selected[0]).unwrap().plane,
    );
    let normal = cross(frame.u, frame.v);
    let mut sections: Vec<_> = selected
        .iter()
        .map(|&id| {
            let mut section = doc.section(id).unwrap();
            if let Some(frame) = doc.base_plane_sketch_frame(id).or_else(|| state.sketch_frames.get(&id).copied().filter(|_|doc.sketch_has_support(id))) { section.frame = frame; }
            (
                dot(sub(section.frame.position, frame.origin), normal),
                id,
                section,
            )
        })
        .collect();
    sections.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (ids, profiles): (Vec<_>,Vec<_>) = sections.into_iter().map(|(_, id, section)| (id, section)).unzip();
    let solid=doc.section_candidate(&ids,Solid::Loft {sections:profiles});
    (Kind::Loft { sections: ids },solid)
}

pub(super) fn description(doc: &Document, kind: &Kind) -> String {
    let name = |id| doc.item(id).unwrap().name.as_str();
    match kind {
        Kind::Rib {source, sketch, ..} => format!("{} joined to {}", name(*sketch), name(*source)),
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
        self.section_job_with_thickness(command, 6.)
    }

    fn section_job_with_thickness(&mut self, command: Sections, rib_thickness: f64) -> Result<Job, String> {
        self.pending_sections = None;
        if self.editor.is_some() {
            return Err("Finish the sketch first".into());
        }
        match command {
            Sections::Sweep if self.selection.len() != 2 => return Err("Sweep needs a profile sketch and a path sketch: Shift-click them in the list".into()),
            Sections::Loft if self.selection.len() < 2 => return Err("Loft needs two or more sketches: Shift-click them in the list".into()),
            _ => {}
        }
        if command == Sections::Rib {
            self.doc.check_feature_inputs(&self.selection)?;
        } else {
            self.doc.check_sketch_inputs(&self.selection)?;
        }
        let candidates = match command {
            Sections::Sweep => {
                let (a, b) = (self.selection[0], self.selection[1]);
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
            Sections::Rib => {
                let (source, sketch) = match self.selection.as_slice() {
                    [a,b] if features::sketch(&self.doc,*a).is_some() => (*b,*a),
                    [a,b] => (*a,*b),
                    [sketch] if features::sketch(&self.doc,*sketch).is_some() => {
                        let bodies:Vec<_> = self.doc.roots().into_iter().filter(|i|i.is_body()).collect();
                        let source = self.doc.sketch_stock(*sketch).map(|(id,_)|id).filter(|id|self.doc.parent_of(*id).is_none())
                            .or_else(|| match bodies.as_slice() { [body]=>Some(body.id), _=>None })
                            .ok_or("Shift-select the body and the Rib sketch.")?;
                        (source,*sketch)
                    }
                    _ => return Err("Select a line sketch and its body for Rib.".into()),
                };
                let thickness = rib_thickness;
                let flipped = false;
                vec![(Kind::Rib {source,sketch,thickness,flipped}, self.doc.rib_candidate(source,sketch,thickness,flipped)?)]
            }
            Sections::Loft => vec![loft(self, &self.selection)],
        };
        let (kinds, bodies): (Vec<_>, Vec<_>) = candidates
            .into_iter()
            .enumerate()
            .map(|(i, (kind, solid))| (kind, (i as u64, solid)))
            .unzip();
        self.pending_sections = Some(Pending {
            command,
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
        let job = self.section_job(command);
        self.start_section_job(command, job)
    }

    pub(super) fn start_sized_rib(&mut self, thickness: f64) -> String {
        let job = self.section_job_with_thickness(Sections::Rib, thickness);
        self.start_section_job(Sections::Rib, job)
    }

    fn start_section_job(&mut self, command: Sections, job: Result<Job, String>) -> String {
        match job {
            Ok(job) => {
                if let Err(reason) = ensure_build_worker(&mut self.section_worker) {
                    self.pending_sections = None;
                    return reason;
                }
                self.section_worker.as_ref().unwrap().submit_first(job);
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
            let id = match self.doc.commit_built_section(pending.revision, kind) {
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
