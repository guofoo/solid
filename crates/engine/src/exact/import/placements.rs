//! Map a part representation's authored coordinate system into the containing representation.
use super::{
    geometry::{Frame, Geometry},
    part21::*,
    solids, units,
};
use makepad_csg_brep::math::Vec3;
use std::collections::{BTreeMap, HashSet};

impl Frame {
    pub const IDENTITY: Self = Self {
        o: Vec3::ZERO,
        x: Vec3::new(1., 0., 0.),
        y: Vec3::new(0., 1., 0.),
        z: Vec3::new(0., 0., 1.),
    };
    fn vector(self, v: Vec3) -> Vec3 {
        self.x * v.x + self.y * v.y + self.z * v.z
    }
    fn compose(self, b: Self) -> Self {
        Self {
            o: self.o + self.vector(b.o),
            x: self.vector(b.x),
            y: self.vector(b.y),
            z: self.vector(b.z),
        }
    }
    fn inverse(self) -> Self {
        let mut r = Self {
            o: Vec3::ZERO,
            x: Vec3::new(self.x.x, self.y.x, self.z.x),
            y: Vec3::new(self.x.y, self.y.y, self.z.y),
            z: Vec3::new(self.x.z, self.y.z, self.z.z),
        };
        r.o = r.vector(self.o) * -1.;
        r
    }
}
pub struct Instance {
    pub id: Id,
    pub mapped: bool,
    pub context: Id,
    pub label: Option<String>,
    pub frame: R<Frame>,
}
struct Child {
    rep: Id,
    axes: R<(Id, Id)>,
}
#[derive(Default)]
struct Rep {
    ctx: Id,
    label: Option<String>,
    solids: Vec<Id>,
    children: Vec<Child>,
}

pub(super) fn geometry(file: &File, ctx: Id) -> R<Geometry<'_>> {
    let (mm, tol, angle) = units::context(file, ctx)?;
    Ok(Geometry {
        file,
        mm,
        tol,
        angle,
        unverified_trims: Default::default(),
    })
}
fn operator(g: &Geometry<'_>, id: Id) -> R<Frame> {
    if g.file
        .has(id, "CARTESIAN_TRANSFORMATION_OPERATOR_3DNON_UNIFORM")
    {
        return Err(
            "non-uniformly scaled placements are unsupported. Export the part at its actual size."
                .into(),
        );
    }
    let derived = g.file.fields(id, "CARTESIAN_TRANSFORMATION_OPERATOR_3D")?;
    let (axes, z) = if derived.len() == 1 {
        (
            g.file.fields(id, "CARTESIAN_TRANSFORMATION_OPERATOR")?,
            derived.at(0)?,
        )
    } else {
        let start = derived
            .len()
            .checked_sub(5)
            .ok_or("incomplete 3D placement")?;
        (&derived[start..start + 4], derived.at(start + 4)?)
    };
    if !matches!(axes.at(3)?, Value::Omitted) && axes.at(3)?.num()? != 1. {
        return Err(
            "scaled placements are unsupported. Export the part at its actual size.".into(),
        );
    }
    let dir = |v: &Value| -> R<Option<Vec3>> {
        if matches!(v, Value::Omitted) {
            Ok(None)
        } else {
            g.dir(v.id()?).map(Some)
        }
    };
    let (x, y, z) = (dir(axes.at(0)?)?, dir(axes.at(1)?)?, dir(z)?);
    let frame = Frame::from_axes(
        g.point(axes.at(2)?.id()?)?,
        z.unwrap_or(Frame::IDENTITY.z),
        x,
    )?;
    // Part 42 second_proj_axis projects the supplied direction onto the
    // perpendicular to X and Z. Its sign decides the handedness.
    if let Some(y) = y {
        let projection = y.dot(frame.y);
        if projection.abs() <= 1e-15 {
            return Err("the placement has no independent second axis".into());
        }
        if projection < 0. {
            return Err(
                "the placement reflects this part. Export it in its final position.".into(),
            );
        }
    }
    Ok(frame)
}
// Count graph visits without expanding the graph. A compact tree of nested maps can
// exceed the input-proportional budget before the first leaf. Skip such a branch as
// a unit so independent solids and smaller maps remain available.
struct Expansion {
    limit: usize,
    remaining: usize,
    cost: BTreeMap<Id, usize>,
    skipped: HashSet<Id>,
}
impl Expansion {
    fn cost(&mut self, id: Id, reps: &BTreeMap<Id, Rep>, active: &mut Vec<Id>) -> usize {
        if let Some(&n) = self.cost.get(&id) { return n; }
        if active.len() >= 64 || active.contains(&id) { return 1; }
        let Some(rep) = reps.get(&id) else { return 1; };
        let mut n = 1 + rep.solids.len();
        active.push(id);
        for child in &rep.children {
            n = n.saturating_add(self.cost(child.rep, reps, active));
            if n > self.limit { break; }
        }
        active.pop();
        self.cost.insert(id, n);
        n
    }
    fn mark_skipped(&self, reps: &BTreeMap<Id, Rep>, reached: &mut HashSet<Id>) {
        let mut pending: Vec<_> = self.skipped.iter().copied().collect();
        let mut seen = HashSet::new();
        while let Some(id) = pending.pop() {
            if !seen.insert(id) { continue; }
            if let Some(rep) = reps.get(&id) {
                reached.extend(&rep.solids);
                pending.extend(rep.children.iter().map(|c| c.rep));
            }
        }
    }
}
fn visit(
    file: &File,
    reps: &BTreeMap<Id, Rep>,
    id: Id,
    frame: R<Frame>,
    path: &mut Vec<Id>,
    emit: &mut impl FnMut(Instance),
    expansion: &mut Expansion,
    omitted: &mut Vec<String>,
) -> R<()> {
    if path.contains(&id) || path.len() >= 64 {
        return Err(format!(
            "cyclic or deeply nested STEP placement at representation #{id}"
        ));
    }
    let rep = reps
        .get(&id)
        .ok_or_else(|| format!("missing shape representation #{id}"))?;
    if !path.is_empty() {
        expansion.remaining = expansion.remaining.checked_sub(1 + rep.solids.len())
            .ok_or("STEP placement expansion limit reached")?;
    }
    path.push(id);
    let label = path.iter().rev().find_map(|r| reps[r].label.as_ref());
    for &i in &rep.solids {
        emit(Instance {
            id: i,
            mapped: path.len() > 1,
            context: rep.ctx,
            label: label.cloned(),
            frame: frame.clone(),
        })
    }
    for child in &rep.children {
        let cost = expansion.cost(child.rep, reps, &mut Vec::new());
        if cost > expansion.remaining {
            if expansion.skipped.insert(child.rep) {
                omitted.push(format!("Mapped representation #{} was left out: its placements exceed this file’s {}-visit expansion limit. Export fewer placements in one file.", child.rep, expansion.limit));
            }
            continue;
        }
        let target = frame.clone().and_then(|parent| {
            let from = reps
                .get(&child.rep)
                .ok_or("missing mapped representation")?;
            let (origin, destination) = child.axes.clone()?;
            let src = geometry(file, from.ctx)?.frame(origin)?;
            let target = geometry(file, rep.ctx)?;
            let dst = if file.has(destination, "AXIS2_PLACEMENT_3D") {
                target.frame(destination)?
            } else {
                operator(&target, destination)?
            };
            Ok(parent.compose(dst.compose(src.inverse())))
        });
        if let Err(reason) = visit(file, reps, child.rep, target, path, emit, expansion, omitted) {
            omitted.push(format!("Placement in representation #{id} was left out: {reason}"));
        }
    }
    path.pop();
    Ok(())
}
// Many exporters leave the B-rep name blank and name just the associated product.
fn product_name<'a>(file: &'a File, definition: &[Value]) -> Option<&'a str> {
    let shape = file
        .fields(definition.first()?.id().ok()?, "PRODUCT_DEFINITION_SHAPE")
        .ok()?;
    let def = file
        .fields(shape.get(2)?.id().ok()?, "PRODUCT_DEFINITION")
        .ok()?;
    let formation = file
        .row(def.get(2)?.id().ok()?)
        .ok()?
        .iter()
        .find(|(tag, _)| tag.starts_with("PRODUCT_DEFINITION_FORMATION"))?;
    let prod = file
        .fields(formation.1.get(2)?.id().ok()?, "PRODUCT")
        .ok()?;
    [prod.get(1), prod.first()]
        .into_iter()
        .flatten()
        .filter_map(|v| v.text().ok())
        .find(|s| !s.is_empty())
}

fn presentation(kind: &str) -> bool {
    kind.ends_with("STYLED_ITEM") || kind.starts_with("ANNOTATION_")
        || kind.ends_with("PRESENTATION_REPRESENTATION")
        || matches!(kind, "PRESENTATION_LAYER_ASSIGNMENT" | "DRAUGHTING_MODEL"
            | "PRESENTATION_AREA" | "PRESENTATION_VIEW")
}

pub(super) struct Items {
    pub bodies: Vec<Instance>,
    pub omitted: Vec<String>,
}

pub(super) fn instances(file: &File) -> R<Items> {
    // Native items and normalized definitions need only the first occurrence and
    // evidence of a second. Do not accumulate an expanded graph for that question.
    let mut bodies = Vec::new();
    let omitted = for_each_instance(file, |instance| {
        if bodies.len() < 2 { bodies.push(instance); }
    })?;
    Ok(Items { bodies, omitted })
}

pub(super) fn for_each_instance(file: &File, mut emit: impl FnMut(Instance)) -> R<Vec<String>> {
    let mut omitted = Vec::new();
    let mut described = HashSet::new();
    let mut references = HashSet::new();
    for row in file.rows.values() {
        for (_, args) in row {
            for value in args {
                super::source::visit(value, &mut |id| { references.insert(id); });
            }
        }
    }
    let mut omit_item = |omitted: &mut Vec<String>, id| {
        if !described.insert(id) { return; }
        let kind = file.kind(id).unwrap_or("missing entity");
        let name = file.fields(id, "REPRESENTATION_ITEM").ok().and_then(|v| v.first())
            .or_else(|| file.row(id).ok()?.iter().find_map(|(_, v)| v.first().filter(|x| x.text().is_ok())))
            .and_then(|v| v.text().ok()).unwrap_or("");
        let reason = if presentation(kind) { "Solid reads geometry only." } else { "Export a closed solid." };
        omitted.push(format!("Item #{id} '{name}' was left out: {kind} is not an advanced solid. {reason}"));
    };
    let all = solids(file).collect::<HashSet<_>>();
    let mut reps = BTreeMap::new();
    let mut referenced = HashSet::new();
    let mut used = HashSet::new();
    let mut relations = Vec::new();
    let mut maps = BTreeMap::new();
    let mut products = BTreeMap::new();
    let mut assemblies = HashSet::new();
    let mut related = Vec::new();
    for (&id, row) in &file.rows {
        if let Some((_, definition)) = row
            .iter()
            .find(|(tag, _)| tag == "SHAPE_DEFINITION_REPRESENTATION")
        {
            if let (Some(label), Some(rep)) = (
                product_name(file, definition),
                definition.get(1).and_then(|v| v.id().ok()),
            ) {
                products.entry(rep).or_insert(label);
            }
        }
        if let Ok(rel) = file.fields(id, "SHAPE_REPRESENTATION_RELATIONSHIP") {
            if !file.has(id, "REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION") {
                let rel = file
                    .fields(id, "REPRESENTATION_RELATIONSHIP")
                    .unwrap_or(rel);
                if let (Some(a), Some(b)) = (
                    rel.get(2).and_then(|v| v.id().ok()),
                    rel.get(3).and_then(|v| v.id().ok()),
                ) {
                    related.push((a, b));
                }
            }
        }
        if let Ok(a) = file.fields(id, "CONTEXT_DEPENDENT_SHAPE_REPRESENTATION") {
            if let Ok(rel) = a.at(0).and_then(Value::id) { assemblies.insert(rel); }
            omitted.push(format!("STEP entity #{id} places an assembly. Export its parts as individual solids."));
        }
        if let Ok(a) = file.fields(id, "REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION") {
            let base = file.fields(id, "REPRESENTATION_RELATIONSHIP").unwrap_or(a);
            let (Ok(child), Ok(parent)) = (base.at(2).and_then(Value::id), base.at(3).and_then(Value::id)) else {
                omitted.push(format!("Placement #{id} was left out: missing child or parent representation."));
                continue;
            };
            let axes = (|| {
                let trans = a
                    .last()
                    .ok_or("missing representation transformation")?
                    .id()?;
                let t = file.fields(trans, "ITEM_DEFINED_TRANSFORMATION")?;
                Ok((t.at(2)?.id()?, t.at(3)?.id()?))
            })();
            relations.push((
                id, parent,
                Child {
                    rep: child,
                    axes,
                },
            ));
        }
        if let Some((_, a)) = row.iter().find(|(k, _)| {
            k == "SHAPE_REPRESENTATION" || k.ends_with("_SHAPE_REPRESENTATION")
        }) {
            let a = file.fields(id, "REPRESENTATION").unwrap_or(a);
            let mut rep = Rep {
                label: a
                    .first()
                    .and_then(|v| v.text().ok())
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned),
                ctx: a.at(2).and_then(Value::id).unwrap_or(0),
                ..Default::default()
            };
            let items = match a.at(1).and_then(Value::list) {
                Ok(items) => items,
                Err(e) => {
                    omitted.push(format!("Representation #{id} was left out: {e}"));
                    continue;
                }
            };
            for value in items {
                let Ok(item) = value.id() else {
                    omitted.push(format!("An item of representation #{id} was left out: expected an entity reference."));
                    continue;
                };
                if all.contains(&item) {
                    rep.solids.push(item);
                    used.insert(item);
                } else if file.has(item, "MAPPED_ITEM") {
                    maps.entry(id).or_insert_with(Vec::new).push(item)
                } else if !file.has(item, "AXIS2_PLACEMENT_3D") && !file.has(item, "AXIS2_PLACEMENT_2D") {
                    omit_item(&mut omitted, item);
                }
            }
            reps.insert(id, rep);
        }
    }
    // Presentation and layer assignments can reference sheets without a shape
    // representation. These are authored items even when they are not DATA roots.
    for (&id, row) in &file.rows {
        let unsupported = row.iter().any(|(kind, _)| {
            presentation(kind) || kind.ends_with("_SURFACE_MODEL")
                || matches!(kind.as_str(), "GEOMETRIC_SET" | "GEOMETRIC_CURVE_SET"
                    | "TESSELLATED_SHELL" | "TESSELLATED_SOLID")
        });
        let loose_geometry = !references.contains(&id) && row.iter().any(|(kind, _)| {
            kind.ends_with("_SURFACE") || kind.ends_with("_SHELL")
                || matches!(kind.as_str(), "PLANE" | "B_SPLINE_SURFACE_WITH_KNOTS"
                    | "SURFACE_OF_REVOLUTION" | "SURFACE_OF_LINEAR_EXTRUSION")
        });
        if unsupported || loose_geometry { omit_item(&mut omitted, id); }
    }
    for (a, b) in related {
        if let Some(&label) = products.get(&a) {
            products.entry(b).or_insert(label);
        } else if let Some(&label) = products.get(&b) {
            products.entry(a).or_insert(label);
        }
    }
    for (id, name) in products {
        if let Some(rep) = reps.get_mut(&id) {
            rep.label.get_or_insert_with(|| name.to_owned());
        }
    }
    for (parent, items) in maps {
        for m in items {
            let mapped = (|| -> R<Child> {
                let a = file.fields(m, "MAPPED_ITEM")?;
                let offset = usize::from(a.len() != 2);
                let base = file.fields(a.at(offset)?.id()?, "REPRESENTATION_MAP")?;
                Ok(Child {
                    rep: base.at(1)?.id()?,
                    axes: (|| Ok((base.at(0)?.id()?, a.at(offset + 1)?.id()?)))(),
                })
            })();
            match mapped {
                Ok(child) => relations.push((m, parent, child)),
                Err(e) => {
                    let name = file.fields(m, "REPRESENTATION_ITEM").or_else(|_| file.fields(m, "MAPPED_ITEM"))
                        .ok().and_then(|v| v.first()?.text().ok()).unwrap_or("");
                    omitted.push(format!("Mapped item #{m} '{name}' was left out: {e}"));
                }
            }
        }
    }
    for (id, parent, mut child) in relations {
        referenced.insert(child.rep);
        if assemblies.contains(&id) {
            child.axes = Err(format!("assembly placement #{id} is unsupported"));
        }
        if let Some(rep) = reps.get_mut(&parent) {
            rep.children.push(child);
        } else {
            omitted.push(format!("Placement #{id} was left out: missing parent representation #{parent}"));
        }
    }
    // A nested map can describe exponentially many occurrences with a few records.
    // Charge both representations and solids, including branches containing no solids.
    let limit = file.rows.len().saturating_mul(16).max(10_000);
    let mut expansion = Expansion { limit, remaining: limit, cost: BTreeMap::new(), skipped: HashSet::new() };
    let mut reached = HashSet::new();
    for &id in reps.keys().filter(|i| !referenced.contains(i)) {
        visit(file, &reps, id, Ok(Frame::IDENTITY), &mut vec![], &mut |instance| {
            reached.insert(instance.id);
            emit(instance);
        }, &mut expansion, &mut omitted)?;
    }
    expansion.mark_skipped(&reps, &mut reached);
    for id in solids(file).filter(|i| !reached.contains(i)) {
        emit(Instance {
            id,
            context: 0,
            mapped: false,
            label: None,
            frame: Err(if used.contains(&id) {
                "cyclic placement with no root representation".into()
            } else {
                format!("solid #{id} has no representation and length unit")
            }),
        })
    }
    Ok(omitted)
}
