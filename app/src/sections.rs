//! Build sketch features before inserting them in the live document.
use super::*;
use solid_engine::{BuildError, Engine, Solid};
use solid_model::Kind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sections {
    Sweep,
    Loft,
    Rib,
}

pub(super) struct Pending {
    pub(super) command: Sections,
    revision: u64,
    selected: Vec<ItemId>,
}

impl State {
    /// A visit ended while its section feature was on the worker: it goes on (`visit.rs`).
    pub(crate) fn rebase_pending_sections(&mut self) {
        let selection = self.inputs().rows().to_vec();
        if let Some(pending) = &mut self.pending_sections { pending.selected = selection; }
    }
}

struct SectionJob {
    request: u64,
    candidates: Vec<(Kind, Solid)>,
}

struct BuiltSection {
    kind: Kind,
    mesh: Arc<Mesh>,
}

pub(super) struct SectionReply {
    pub request: u64,
    result: Result<BuiltSection, BuildError>,
}

impl SectionJob {
    fn build(self, engine: &mut dyn Engine, stop: &dyn Fn() -> bool) -> SectionReply {
        let mut first_error = None;
        for (kind, solid) in self.candidates {
            if stop() {
                return SectionReply { request: self.request, result: Err(BuildError::cancelled()) };
            }
            match engine.build_cancellable(&solid, stop) {
                Ok(mesh) => return SectionReply { request: self.request, result: Ok(BuiltSection { kind, mesh }) },
                Err(error) => { first_error.get_or_insert(error); }
            }
        }
        SectionReply { request: self.request, result: Err(first_error.expect("at least one section candidate")) }
    }
}

impl Pending {
    pub(super) fn current(&self, s: &State) -> bool {
        self.revision == s.doc.revision()
            && self.selected == s.inputs().rows()
            && s.editor.is_none()
            && s.drag.is_none()
    }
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
    fn section_job(&mut self, command: Sections) -> Result<SectionJob, String> {
        self.section_job_with_thickness(command, 6.)
    }

    fn section_job_with_thickness(&mut self, command: Sections, rib_thickness: f64) -> Result<SectionJob, String> {
        self.pending_sections = None;
        if self.editor.is_some() {
            return Err("Finish the sketch first".into());
        }
        match command {
            Sections::Sweep if self.inputs().rows().len() != 2 => return Err("Sweep needs a profile sketch and a path sketch: Shift-click them in the list".into()),
            Sections::Loft if self.inputs().rows().len() < 2 => return Err("Loft needs two or more sketches: Shift-click them in the list".into()),
            _ => {}
        }
        let candidates = match command {
            Sections::Sweep => self.doc.sweep_candidates(self.inputs().rows()[0], self.inputs().rows()[1])?,
            Sections::Rib => vec![self.doc.rib_candidate_for_selection(self.inputs().rows(), rib_thickness)?],
            Sections::Loft => vec![self.doc.loft_candidate(self.inputs().rows(), |id| self.sketch_frames.get(&id).copied())?],
        };
        self.pending_sections = Some(Pending {
            command,
            revision: self.doc.revision(),
            selected: self.inputs().rows().to_vec(),
        });
        self.section_request += 1;
        Ok(SectionJob { request: self.section_request, candidates })
    }

    pub(super) fn start_sections(&mut self, command: Sections) -> String {
        if let Err(reason) = self.finish_sketch_for_feature(command != Sections::Loft, command == Sections::Rib) {
            return reason;
        }
        let job = self.section_job(command);
        self.start_section_job(command, job)
    }

    pub(super) fn start_sized_rib(&mut self, thickness: f64) -> String {
        let job = self.section_job_with_thickness(Sections::Rib, thickness);
        self.start_section_job(Sections::Rib, job)
    }

    fn start_section_job(&mut self, command: Sections, job: Result<SectionJob, String>) -> String {
        match job {
            Ok(job) => {
                if let Err(reason) = ensure_build_worker(&mut self.section_worker) {
                    self.pending_sections = None;
                    return reason;
                }
                self.section_worker.as_ref().unwrap().submit_task(move |engine, stop| job.build(engine, stop));
                format!("Building {command:?}")
            }
            Err(reason) => reason,
        }
    }

    pub(super) fn finish_section(&mut self, reply: SectionReply) -> Option<String> {
        if reply.request != self.section_request {
            return None;
        }
        let pending = self.pending_sections.take()?;
        if !pending.current(self) {
            return None;
        }
        let BuiltSection { kind, mesh } = match reply.result {
            Ok(built) => built,
            Err(error) => return Some(error.message),
        };
        let id = match self.doc.commit_built_section(pending.revision, &kind) {
            Ok(id) => id,
            Err(reason) => return Some(reason),
        };
        self.set_input_rows(vec![id]);
        self.inputs_mut().parts_mut().clear();
        self.added.push(id);
        self.accept_body(id, Ok(mesh));
        Some(format!("{}: {}", self.doc.item(id)?.name, description(&self.doc, &kind)))
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod draft_tests;
