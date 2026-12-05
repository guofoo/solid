use super::*;

#[derive(Clone, Copy, Debug)]
pub(super) enum Operation {
    Run(Command),
    OnRow(ItemId, Command),
    Rename,
    Choose,
    /// A reference plane, or a standard plane when there is none, ends Mirror's wait.
    MirrorOn(Option<ItemId>, solid_model::Plane3),
    /// The part's build given up for time is started again (N-088).
    Rebuild(ItemId),
    /// The axis Revolve waits for (N-088).
    RevolveAbout(solid_model::RevolveAxis),
    Other,
    PickOther(PickedPart),
    Measure(PickedPart),
}

impl Operation {
    pub(super) fn leaves_visit(self) -> bool {
        match self {
            Self::Other | Self::PickOther(_) | Self::MirrorOn(..) | Self::RevolveAbout(_) | Self::Choose
                | Self::Run(Command::Fit | Command::View(_) | Command::Perspective | Command::Display(_)) => false,
            Self::Run(_) | Self::OnRow(..) | Self::Rename | Self::Measure(_) | Self::Rebuild(_) => true,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Entry(pub(super) &'static str, pub(super) Operation);

impl App {
    pub(super) fn show_other(&mut self, cx: &mut Cx, at: Vec2d, hits: impl IntoIterator<Item = PickedPart>) {
        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        let entries: Vec<_> = hits.into_iter().filter_map(|hit| {
            let body = self.s.bodies.get(&hit.body)?;
            if viewport.drawn_mesh(hit.body).is_some_and(|drawn| !Arc::ptr_eq(&drawn, &body.view)) { return None; }
            let (mut label,_) = self.s.part_caption(&hit).ok()?;
            let mesh = &body.mesh;
            let name = match hit.part {
                Part::Face(i) => mesh.face_description(i as usize),
                Part::Edge(i) => mesh.edge_description(i as usize),
            };
            if let Some(name) = name { label.push_str(&format!(" ({name})")); }
            Some((label, Operation::PickOther(hit)))
        }).enumerate().map(|(i,(label,op))|(format!("{}. {label}",i+1),op)).collect();
        if entries.is_empty() { self.status(cx,"No faces or edges under the pointer"); }
        else { self.show_popup(cx,at,Target::Alternatives,entries,None); }
    }
}
