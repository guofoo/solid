//! Map a part representation's authored coordinate system into the containing representation.
use super::{
    geometry::{Frame, Geometry},
    part21::*,
    solids, units,
};
use makepad_csg_brep::math::Vec3;
use std::collections::{BTreeMap, HashMap, HashSet};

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
    pub context: Id,
    pub frame: R<Frame>,
}
struct Child {
    rep: Id,
    origin: Id,
    target: Id,
}
#[derive(Default)]
struct Rep {
    ctx: Id,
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
    })
}
fn operator(g: &Geometry<'_>, id: Id) -> R<Frame> {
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
        return Err("scaled placements are unsupported. Export the part at its actual size.".into());
    }
    let dir = |v: &Value| -> R<Option<Vec3>> {
        if matches!(v, Value::Omitted) {
            Ok(None)
        } else {
            g.dir(v.id()?).map(Some)
        }
    };
    let (x, y, z) = (dir(axes.at(0)?)?, dir(axes.at(1)?)?, dir(z)?);
    let identity = Frame::IDENTITY;
    let z = z
        .or_else(|| x.zip(y).map(|(x, y)| x.cross(y)))
        .unwrap_or(identity.z);
    if z.length() < 1e-12 {
        return Err("the placement has parallel axes".into());
    }
    let z = z * (1. / z.length());
    let x = x
        .or_else(|| y.map(|y| y.cross(z)))
        .unwrap_or(if z.x.abs() < 0.9 {
            identity.x
        } else {
            identity.y
        });
    let x = x - z * z.dot(x);
    if x.length() < 1e-12 {
        return Err("the placement has parallel axes".into());
    }
    let x = x * (1. / x.length());
    let orthogonal = z.cross(x);
    if y.is_some_and(|y| y.dot(orthogonal) < 1. - 1e-8) {
        return Err(
            "the placement reflects or skews this part. Export it in its final position.".into(),
        );
    }
    Ok(Frame {
        o: g.point(axes.at(2)?.id()?)?,
        x,
        y: orthogonal,
        z,
    })
}
fn visit(
    file: &File,
    reps: &BTreeMap<Id, Rep>,
    id: Id,
    frame: R<Frame>,
    path: &mut Vec<Id>,
    out: &mut Vec<Instance>,
) -> R<()> {
    if path.contains(&id) || path.len() >= 64 {
        return Err(format!(
            "cyclic or deeply nested STEP placement at representation #{id}"
        ));
    }
    path.push(id);
    let rep = reps
        .get(&id)
        .ok_or_else(|| format!("missing shape representation #{id}"))?;
    for &i in &rep.solids {
        out.push(Instance {
            id: i,
            context: rep.ctx,
            frame: frame.clone(),
        })
    }
    for child in &rep.children {
        let target = frame.clone().and_then(|parent| {
            let from = reps
                .get(&child.rep)
                .ok_or("missing mapped representation")?;
            let src = geometry(file, from.ctx)?.frame(child.origin)?;
            let target = geometry(file, rep.ctx)?;
            let dst = if file.has(child.target, "AXIS2_PLACEMENT_3D") {
                target.frame(child.target)?
            } else {
                operator(&target, child.target)?
            };
            Ok(parent.compose(dst.compose(src.inverse())))
        });
        visit(file, reps, child.rep, target, path, out)?;
    }
    path.pop();
    Ok(())
}
pub(super) fn instances(file: &File) -> R<Vec<Instance>> {
    let all = solids(file).collect::<HashSet<_>>();
    let mut reps = BTreeMap::new();
    let mut referenced = HashSet::new();
    let mut used = HashSet::new();
    let mut relations = Vec::new();
    let mut maps = HashMap::new();
    for (&id, row) in &file.rows {
        if file.has(id, "CONTEXT_DEPENDENT_SHAPE_REPRESENTATION") {
            return Err(format!(
                "STEP entity #{id} places an assembly. Export its parts as individual solids."
            ));
        }
        if let Ok(a) = file.fields(id, "REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION") {
            let base = file.fields(id, "REPRESENTATION_RELATIONSHIP").unwrap_or(a);
            let trans = a
                .last()
                .ok_or("missing representation transformation")?
                .id()?;
            let t = file.fields(trans, "ITEM_DEFINED_TRANSFORMATION")?;
            relations.push((
                base.at(3)?.id()?,
                Child {
                    rep: base.at(2)?.id()?,
                    origin: t.at(2)?.id()?,
                    target: t.at(3)?.id()?,
                },
            ));
        }
        if let Some((_, a)) = row.iter().find(|(k, _)| {
            matches!(
                k.as_str(),
                "ADVANCED_BREP_SHAPE_REPRESENTATION"
                    | "MANIFOLD_SURFACE_SHAPE_REPRESENTATION"
                    | "SHAPE_REPRESENTATION"
                    | "FACETED_BREP_SHAPE_REPRESENTATION"
            )
        }) {
            let mut rep = Rep {
                ctx: a.at(2)?.id()?,
                ..Default::default()
            };
            for item in a.at(1)?.ids()? {
                if all.contains(&item) {
                    rep.solids.push(item);
                    used.insert(item);
                } else if file.has(item, "MAPPED_ITEM") {
                    maps.entry(id).or_insert_with(Vec::new).push(item)
                }
            }
            reps.insert(id, rep);
        }
    }
    for (parent, items) in maps {
        for m in items {
            let a = file.fields(m, "MAPPED_ITEM")?;
            let base = file.fields(a.at(1)?.id()?, "REPRESENTATION_MAP")?;
            relations.push((
                parent,
                Child {
                    rep: base.at(1)?.id()?,
                    origin: base.at(0)?.id()?,
                    target: a.at(2)?.id()?,
                },
            ));
        }
    }
    for (parent, child) in relations {
        referenced.insert(child.rep);
        reps.get_mut(&parent)
            .ok_or_else(|| format!("missing parent representation #{parent}"))?
            .children
            .push(child)
    }
    let mut out = vec![];
    for &id in reps.keys().filter(|i| !referenced.contains(i)) {
        visit(file, &reps, id, Ok(Frame::IDENTITY), &mut vec![], &mut out)?
    }
    let reached = out.iter().map(|p| p.id).collect::<HashSet<_>>();
    for id in solids(file).filter(|i| !reached.contains(i)) {
        out.push(Instance {
            id,
            context: 0,
            frame: Err(if used.contains(&id) {
                "cyclic placement with no root representation".into()
            } else {
                format!("solid #{id} has no representation and length unit")
            }),
        })
    }
    Ok(out)
}
