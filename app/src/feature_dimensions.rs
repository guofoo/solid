//! A model-space label carries the owner and field that drive it, including an absorbed tool.
use super::*;
use solid_model::Kind;
use solid_viewport::{math::apply, LabelLook, SceneLabel};

const FIRST_LABEL: u64 = 1 << 60;

#[derive(Clone, Copy)]
pub(super) enum Driver { Size(usize), Constraint(u32) }
impl Driver {
    pub(super) fn field(self) -> Field {
        match self { Self::Size(i) => Field::Size(i), Self::Constraint(k) => Field::Dimension(k) }
    }
}

struct Dimension {
    owner: ItemId,
    driver: Driver,
    caption: &'static str,
    number: f64,
    label: SceneLabel,
}

pub(super) struct Inspector {
    feature: ItemId,
    revision: u64,
    dimensions: Vec<Dimension>,
    active: Option<usize>,
}

impl Inspector {
    fn new(s: &State, feature: ItemId) -> Self {
        let mut dimensions = Vec::new();
        let mut push = |owner, driver, caption, number, text, at| {
            let id = FIRST_LABEL + dimensions.len() as u64;
            dimensions.push(Dimension { owner, driver, caption, number, label: SceneLabel {
                id, at, text, look: LabelLook::Dimension, clear_of: None,
            }});
        };
        let item = s.doc.item(feature).unwrap();
        let tools = if matches!(item.kind, Kind::Combine { .. }) {
            s.doc.inputs_of(feature).into_iter().skip(1).collect()
        } else { vec![item] };
        let root = combine::root_of(&s.doc, feature).unwrap();
        for item in tools {
            let parameter = match &item.kind {
                Kind::Extrude {height,..} if features::cut_tool(&s.doc,item.id) => Some(("Depth",height.abs())),
                Kind::Extrude {height,..} => Some(("Height",*height)),
                Kind::Fillet {radius,..} => Some(("Radius",*radius)),
                Kind::Hole {diameter,..} => Some(("Diameter",*diameter)),
                Kind::Chamfer {size,..} => Some(("Size",*size)),
                Kind::Shell {thickness,..} => Some(("Thickness",*thickness)),
                _ => None,
            };
            if let Some((caption, number)) = parameter {
                let body = s.displayed_items().into_iter().find(|i|
                    i.id==root.id || (s.rollback_body()==Some(i.id) && combine::root_of(&s.doc,i.id).is_some_and(|r| r.id==root.id)));
                let at = body.and_then(|body| {
                    let mesh = &s.bodies.get(&body.id)?.mesh;
                    let mut surfaces = mesh.face_names.iter().zip(&mesh.face_info).filter(|(name,_)|
                        name.as_ref().is_some_and(|n| n.faces.iter().any(|f|f.item==item.id)));
                    let at = surfaces.next().map_or(mesh.centre,|(_,face)|face.middle);
                    Some(apply(&s.scene_matrix(body), at))
                }).unwrap_or_else(|| apply(&features::world_matrix(&s.doc,item.id),[0.;3]));
                push(item.id,Driver::Size(0),caption,number,format!("{caption} {} mm",show_number(number)),at);
                if let Kind::Hole {depth:Some(depth),..} = item.kind {
                    let mut end=at;
                    if let Kind::Hole {at:entry,..} = &item.kind {
                        end = apply(&features::world_matrix(&s.doc,item.id),std::array::from_fn(|i|entry.point[i]-depth*entry.normal[i]));
                    }
                    push(item.id,Driver::Size(1),"Depth",depth,format!("Depth {} mm",show_number(depth)),end);
                }
            }
            for sketch in s.doc.inputs_of(item.id) {
                if let (Some(sk),Some(g)) = (features::sketch(&s.doc,sketch.id),s.doc.sketch_geometry(sketch.id)) {
                    for (k,at,text,number) in dimensions::display::feature_labels(sk,&g,s.sketch_matrix(sketch.id)) {
                        push(sketch.id,Driver::Constraint(k),"Value",number,text,at);
                    }
                }
            }
        }
        Self {feature,revision:s.doc.revision(),dimensions,active:None}
    }

    pub(super) fn labels(&self) -> impl Iterator<Item=SceneLabel> + '_ {
        self.dimensions.iter().enumerate().map(|(i,d)| {
            let mut label = d.label.clone();
            if self.active==Some(i) { label.look=LabelLook::Picked; }
            label
        })
    }
}

impl App {
    pub(super) fn inspect_feature(&mut self,cx:&mut Cx,id:ItemId) {
        let inspector=Inspector::new(&self.s,id);
        if inspector.dimensions.is_empty() { return; }
        self.inspector=Some(inspector);
        self.ui.solid_viewport(cx,ids!(viewport)).set_label_picking(true);
        self.refresh_measure_overlay(cx);
        self.status(cx,"Click a dimension to edit it. Escape closes the dimensions");
    }

    pub(super) fn refresh_driving_dimensions(&mut self) {
        let Some(i)=&self.inspector else { return };
        if self.s.selection!=[i.feature] || self.s.doc.item(i.feature).is_none() { self.inspector=None; }
        else if i.revision!=self.s.doc.revision() {
            let mut next=Inspector::new(&self.s,i.feature);
            next.active=i.active.filter(|idx| *idx<next.dimensions.len());
            self.inspector=Some(next);
        }
    }

    pub(super) fn show_driving_field(&mut self,cx:&mut Cx) {
        let active=self.inspector.as_ref().and_then(|i|i.dimensions.get(i.active?));
        self.ui.widget(cx,ids!(driving_row)).set_visible(cx,active.is_some());
        if let Some(d)=active {
            self.ui.label(cx,ids!(driving_caption)).set_text(cx,d.caption);
            self.show_field(cx,ids!(driving_value),Field::Driving(d.owner,d.driver),show_number(d.number));
        }
    }

    pub(super) fn pick_driving_dimension(&mut self,cx:&mut Cx,id:u64)->bool {
        let Some(i)=&mut self.inspector else { return false };
        let Some(index)=id.checked_sub(FIRST_LABEL).and_then(|j|usize::try_from(j).ok()).filter(|idx|*idx<i.dimensions.len()) else { return false };
        i.active=Some(index);
        self.show_driving_field(cx);
        self.refresh_measure_overlay(cx);
        self.ui.widget(cx,ids!(driving_value)).set_key_focus(cx);
        true
    }
}
