//! Capture the displayed face once. Only the matching command may write its attachment.
use super::*;

struct Prepared {
    plane: Plane,
    position: P3,
    rotation: P3,
    support: Option<(solid_engine::PickName, solid_engine::FaceGrid, Plane)>,
    corners: Vec<P2>,
}

impl Prepared {
    fn new(mesh: &Mesh, face: usize, pick: FacePick) -> Self {
        let (plane, position, rotation) = sketch_placement_on_face(pick);
        let frame = features::sketch_plane(placement_matrix(position, rotation), plane);
        Self { plane, position, rotation, support: mesh.sketch_support(face), corners: face_corners(mesh, frame) }
    }
}

pub(in crate) struct PendingFaceSketch {
    revision: u64,
    intent: u64,
    body: ItemId,
    sketch: Option<ItemId>,
    ready: Option<std::sync::mpsc::Receiver<Prepared>>,
}

impl State {
    fn apply_face_sketch(&mut self, body: ItemId, sketch: Option<ItemId>, at: Prepared) -> Result<String,String> {
        let local = (at.position, at.rotation);
        if let Some(id) = sketch {
            let (name,grid,plane) = at.support.ok_or("This face has no lasting name. Pick a flat face on an exact body.")?;
            let message = self.doc.attach_sketch(id, body, name, grid, plane, local)?;
            self.picks.clear();
            self.sketch_frames.remove(&id);
            return Ok(message);
        }
        let pose = solid_engine::placement_from_matrix(features::world_matrix(&self.doc,body));
        let (p,r) = compose_placements(pose, local);
        self.doc.begin_group();
        let added = self.doc.add_sketch_placed(at.plane,p,r).ok_or_else(|| "The sketch placement is invalid".to_string()).and_then(|id| {
            if let Some((name,grid,plane)) = at.support {
                self.doc.attach_sketch(id,body,name,grid,plane,local)?;
            }
            Ok(id)
        });
        self.doc.end_group();
        let id = added?;
        self.selection = vec![id];
        self.picks.clear();
        let message = self.enter_editor(id,SketchTool::Line,at.corners);
        self.editor.as_mut().unwrap().on_picked_face = true;
        Ok(message)
    }

    #[cfg(test)]
    pub(in crate) fn sketch_on_face(&mut self) -> Result<String,String> {
        let (body, pick) = self.picked_face(Finish::SketchOnFace)?;
        let Part::Face(face) = self.picks[0].part else { unreachable!() };
        let at = Prepared::new(&self.bodies[&body].mesh,face as usize,pick);
        self.apply_face_sketch(body,None,at)
    }
}

impl App {
    pub(in crate) fn start_face_sketch(&mut self, cx:&mut Cx, sketch:Option<ItemId>) {
        let result = self.s.picked_face(Finish::SketchOnFace).and_then(|(body,_)| {
            if let Some(id)=sketch { self.s.doc.check_sketch_support(id,body)?; }
            self.pending_face_sketch=Some(PendingFaceSketch { revision:self.s.doc.revision(), intent:self.s.pick_intent,
                body,sketch,ready:None });
            Ok(())
        });
        match result {
            Ok(()) => { self.status(cx,"Finding the sketch face"); self.take_face_sketch(cx); }
            Err(reason) => self.status(cx,&reason),
        }
    }

    pub(in crate) fn take_face_sketch(&mut self,cx:&mut Cx) {
        let Some(p)=&mut self.pending_face_sketch else { return };
        if p.revision!=self.s.doc.revision() || p.intent!=self.s.pick_intent || self.s.editor.is_some()
            || p.sketch.is_some_and(|id|self.s.selection!=[id]) {
            self.pending_face_sketch=None;
            return;
        }
        let Some(current)=self.s.bodies.get(&p.body).filter(|b|b.current) else {
            self.pending_face_sketch=None;
            self.status(cx,"The body changed. Pick a flat face again.");
            return;
        };
        if !current.mesh.exact && self.s.root_builds.pending.contains(&p.body) { return; }
        let [PickedPart {body,part:Part::Face(i),point,normal}] = self.s.picks[..] else {
            self.pending_face_sketch=None;
            self.status(cx,"Pick a flat face, then try again.");
            return;
        };
        if body!=p.body { self.pending_face_sketch=None; return; }
        if let Some(ready)=&p.ready {
            let Ok(at)=ready.try_recv() else {return};
            let sketch=p.sketch;
            self.pending_face_sketch=None;
            let answer=self.s.apply_face_sketch(body,sketch,at);
            if answer.is_ok() && sketch.is_none() {
                self.ui.text_input(cx,ids!(sketch_size)).set_text(cx,"");
                self.ui.widget(cx,ids!(viewport)).set_key_focus(cx);
            }
            self.document_changed(cx);
            self.status(cx,&answer.unwrap_or_else(|e|e));
        } else {
            let mesh=current.mesh.clone();
            let (send,ready)=std::sync::mpsc::channel();
            p.ready=Some(ready);
            self.ui.solid_viewport(cx,ids!(viewport)).prepare_replacement(move || {
                let normal=mesh.face_info[i as usize].normal.unwrap_or(normal);
                if send.send(Prepared::new(&mesh,i as usize,FacePick {point,normal})).is_ok() { SignalToUI::set_ui_signal(); }
            });
        }
    }
}
