//! File version 13. Persist document IDs and generating roles, never kernel indices.
use super::{quoted, Document, Kind, Value};
use solid_engine::{PickName, RepeatKind, RepeatName, SurfaceName};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

pub(super) const SINCE: u64 = 13;

// File spellings are independent of enum discriminants. Read and write
// use the same closed list, including the unnumbered fallback. Adding a
// repeat kind still requires a new document version (N-418).
fn repeat_key(kind: RepeatKind) -> &'static str {
    match kind {
        RepeatKind::Uncounted => "uncounted",
        RepeatKind::Mirror => "mirror",
        RepeatKind::LinearRow => "linear_row",
        RepeatKind::LinearGrid => "linear_grid",
        RepeatKind::Circular => "circular",
        RepeatKind::SketchPoints => "sketch_points",
    }
}

fn fields(f: &SurfaceName) -> String {
    let mut out = format!(r#""item":{},"role":{}"#, f.item, quoted(&f.role));
    if let Some(id) = f.curve {
        out.push_str(&format!(r#","curve":{id}"#));
    }
    out
}

// A blend or inner wall can itself have a blend or inner wall for a parent.
// Write children before their owner, keeping JSON nesting independent of history depth.
fn ancestors(face: &SurfaceName, list: &mut Vec<String>) {
    for parent in &face.parents {
        ancestors(parent, list);
    }
    list.push(format!(
        r#"{{{},"arity":{}}}"#,
        fields(face),
        face.parents.len()
    ));
}

fn surface(f: &SurfaceName) -> String {
    let mut out = fields(f);
    if !f.parents.is_empty() {
        let mut list = Vec::new();
        for p in &f.parents {
            ancestors(p, &mut list);
        }
        out.push_str(&format!(r#","parents":[{}]"#, list.join(",")));
    }
    format!("{{{out}}}")
}

// A live name can change after the last loss. Give an older reader the
// sentence shown at Save, before it drops the kinds (N-435). The document
// already knows when to replay an earlier sentence whole (N-421).
fn description<'a>(doc: &Document, pick: &'a PickName) -> Cow<'a, str> {
    if pick.removed_repeats.is_empty() {
        Cow::Borrowed(&pick.description)
    } else {
        Cow::Owned(doc.pick_description(pick))
    }
}

pub(super) fn descriptions_current(doc: &Document, item: &super::Item) -> bool {
    item.pick_names.iter().flatten().all(|pick| description(doc, pick) == pick.description)
}

pub(super) fn write(doc: &Document, names: &[Option<PickName>]) -> String {
    names
        .iter()
        .map(|n| match n {
            None => "null".into(),
            Some(n) => {
                let removed = if n.removed_owners.is_empty() { String::new() } else {
                    let pairs = n.removed_owners.iter().map(|(id,label)| format!("[{id},{}]",quoted(label))).collect::<Vec<_>>();
                    format!(r#","removed_owners":[{}]"#,pairs.join(","))
                };
                let repeats = if n.removed_repeats.is_empty() { String::new() } else {
                    let entries = n.removed_repeats.iter().map(|(id, repeat)| {
                        format!("[{id},{},{}]", quoted(&repeat.label), quoted(repeat_key(repeat.kind)))
                    }).collect::<Vec<_>>();
                    format!(r#","removed_repeats":[{}]"#, entries.join(","))
                };
                let centre = if n.is_centred() { r#","centred":true"# } else { "" };
                let distance=n.edge_distance().map(|v|format!(r#","edge_distance":{v:?}"#)).unwrap_or_default();
                let anchor = n.anchor().map(|p|format!(r#","anchor":{p:?}"#)).unwrap_or_default();
                let offset = n
                    .offset()
                    .map(|p| format!(r#","offset":{p:?}"#))
                    .unwrap_or_default();
                let ends = if let Some(first) = n.corner_first() {
                    let faces = n.ends.iter().flatten().map(surface).collect::<Vec<_>>().join(",");
                    format!(r#","corner":{{"first":{first},"faces":[{faces}]}}"#)
                } else if n.ends.is_empty() {
                    String::new()
                } else {
                    let a = n
                        .ends
                        .iter()
                        .map(|v| {
                            format!("[{}]", v.iter().map(surface).collect::<Vec<_>>().join(","))
                        })
                        .collect::<Vec<_>>()
                        .join(",");
                    if n.faces.len() == 1 { format!(r#","piece":{a}"#) } else { format!(r#","ends":[{a}]"#) }
                };
                let split = if n.split_junction { r#","split_junction":true"# } else { "" };
                let beside = n.piece_beside.map(|side| format!(r#","beside":{side}"#)).unwrap_or_default();
                let labels = n
                    .curve_labels
                    .iter()
                    .map(|s| s.as_deref().map(quoted).unwrap_or_else(|| "null".into()))
                    .collect::<Vec<_>>()
                    .join(",");
                format!(
                    r#"{{"faces":[{}],"description":{},"curve_labels":[{labels}]{ends}{split}{beside}{offset}{anchor}{removed}{repeats}{distance}{centre}}}"#,
                    n.faces.iter().map(surface).collect::<Vec<_>>().join(","),
                    quoted(&description(doc, n))
                )
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn read_fields(v: &Value) -> Option<SurfaceName> {
    let item = v.get("item")?.as_u64()?;
    let role = v.get("role")?.as_str()?.to_owned();
    if !SurfaceName::recognizes_role(&role) { return None; }
    let curve = match v.get("curve") {
        None => None,
        Some(v) => Some(u32::try_from(v.as_u64()?).ok()?),
    };
    Some(SurfaceName {
        item,
        role,
        curve,
        parents: Vec::new(),
    })
}

fn read_surface(v: &Value) -> Option<SurfaceName> {
    let mut face = read_fields(v)?;
    if let Some(list) = v.get("parents") {
        let mut pending = Vec::<(SurfaceName, usize)>::new();
        for record in list.as_arr()? {
            let mut node = read_fields(record)?;
            let arity = usize::try_from(record.get("arity")?.as_u64()?).ok()?;
            let start = pending.len().checked_sub(arity)?;
            let depth = 1 + pending[start..].iter().map(|(_, d)| *d).max().unwrap_or(0);
            if depth > 64 {
                return None;
            } // The exact recipe supports 64 operations.
            node.parents.extend(pending.drain(start..).map(|(p, _)| p));
            pending.push((node, depth));
        }
        face.parents.extend(pending.into_iter().map(|(p, _)| p));
    }
    Some(face)
}

/// N-421. Read the optional words only once the picks, including their
/// ends, and the live rows are known. No error here can discard a pick.
pub(super) fn read_removed_repeats(
    entry: &Value,
    item: &mut super::Item,
    live: &HashMap<u64, usize>,
    notes: &mut Vec<String>,
) {
    if item.pick_names.is_empty() { return; }
    let Some(raw) = entry.get("pick_names").and_then(Value::as_arr) else { return };
    let mut omitted = false;
    for (value, pick) in raw.iter().zip(&mut item.pick_names) {
        let Some(pick) = pick else { continue };
        let Some(records) = value.get("removed_repeats") else { continue };
        let Some(entries) = records.as_arr() else {
            omitted = true;
            continue;
        };
        let slots: HashSet<_> = crate::document::repeat_slots(pick).collect();
        let mut seen = HashSet::new();
        for entry in entries {
            // Even a bare ID or a list of the wrong length counts (N-435).
            let fields = entry.as_arr();
            let Some(id) = fields.and_then(|list| list.first()).unwrap_or(entry).as_u64() else {
                omitted = true;
                continue;
            };
            // Neither entry can speak for a repeated id, in either order.
            if !seen.insert(id) {
                pick.removed_repeats.remove(&id);
                omitted = true;
                continue;
            }
            let Some([_, label, key]) = fields else {
                omitted = true;
                continue;
            };
            let kind = RepeatKind::ALL.into_iter().find(|&k| Some(repeat_key(k)) == key.as_str());
            let (Some(label), Some(kind)) = (label.as_str(), kind) else {
                omitted = true;
                continue;
            };
            if live.contains_key(&id) || !slots.contains(&id)
                || pick.removed_owners.get(&id).map(String::as_str) != Some(label) {
                omitted = true;
                continue;
            }
            pick.removed_repeats.insert(id, RepeatName { label: label.to_owned(), kind });
        }
    }
    if omitted {
        notes.push(format!("{} has a removed repeat record that could not be used. Save will leave it out", item.name));
    }
}

pub(super) fn read(
    item: &Value,
    kind: &Kind,
    version: u64,
    repaired: &mut bool,
) -> Result<Vec<Option<PickName>>, String> {
    let Some(value) = item.get("pick_names").filter(|_| version >= SINCE) else {
        return Ok(vec![]);
    };
    let bad = || "has invalid named picks".to_string();
    let Value::Arr(list) = value else {
        return Err(bad());
    };
    let (count, arity) = match kind {
        Kind::Combine { end: crate::ExtrusionEnd::UpToFace, .. } => (1, 1),
        Kind::Plane(plane) => (plane.support.faces().len(), 1),
        Kind::Sketch(sk) if version >= super::sketch::SUPPORT_SINCE && (sk.attachment.is_some() || !sk.part_curves.is_empty()) => (1 + sk.part_curves.len(),1),
        Kind::Fillet { edges, .. } | Kind::Chamfer { edges, .. } => (edges.len(), 2),
        Kind::Mirror { .. } if item.get("mirror").and_then(|m| m.get("plane")).and_then(Value::as_str) == Some("face") => (1, 1),
        Kind::Pattern { pattern: crate::PatternKind::CircularPick { .. }, .. } => {
            let arity = list.first().and_then(|v| v.get("faces")).and_then(Value::as_arr).map(|v| v.len()).ok_or_else(bad)?;
            if !(1..=2).contains(&arity) { return Err(bad()); }
            (1, arity)
        }
        Kind::Pattern { pattern: crate::PatternKind::LinearCylinder { .. }, .. } => (1, 1),
        Kind::Pattern { pattern, .. } if pattern.uses_edge() => (1, 2),
        Kind::Hole{..} if list.len()==3 && version>=super::sketch::PART_REFERENCES_SINCE=>(3,1),
        Kind::Hole { .. } => (1, 1),
        Kind::Shell { open, .. } if !open.is_empty() => (open.len(), 1),
        _ => return Err(bad()),
    };
    if list.len() != count {
        return Err(bad());
    }
    let names: Vec<_> = list
        .iter()
        .enumerate().map(|(i,v)| {
            if v.is_null() {
                return Ok(None);
            }
            let Some(Value::Arr(faces)) = v.get("faces") else {
                return Err(bad());
            };
            let arity = if i > 0 && matches!(kind, Kind::Sketch(_) | Kind::Hole { .. }) {
                if version >= super::PLANE_PROJECTIONS_SINCE && faces.len() == 1
                    && matches!(kind, Kind::Sketch(sk) if sk.projected_sources.contains_key(&sk.part_curves[i - 1].0))
                { 1 } else { 2 }
            } else { arity };
            if faces.len() != arity {
                return Err(bad());
            }
            let faces = faces
                .iter()
                .map(read_surface)
                .collect::<Option<_>>()
                .ok_or_else(bad)?;
            let description = v
                .get("description")
                .and_then(Value::as_str)
                .ok_or_else(bad)?
                .to_string();
            let mut name = PickName::new(faces, description);
            if let Some(removed) = v.get("removed_owners") {
                for pair in removed.as_arr().ok_or_else(bad)? {
                    let [id,label] = pair.as_arr().ok_or_else(bad)? else { return Err(bad()) };
                    name.removed_owners.insert(id.as_u64().ok_or_else(bad)?,label.as_str().ok_or_else(bad)?.to_owned());
                }
            }
            if let Some(ends) = v.get("ends") {
                let ends = ends.as_arr().ok_or_else(bad)?;
                if arity != 2 || ends.len() != 2 {
                    return Err(bad());
                }
                for end in ends {
                    name.ends.push(
                        end.as_arr()
                            .ok_or_else(bad)?
                            .iter()
                            .map(read_surface)
                            .collect::<Option<_>>()
                            .ok_or_else(bad)?,
                    );
                }
            }
            if let Some(flag) = v.get("split_junction") {
                if version < super::SPLIT_JUNCTION_SINCE || flag.as_bool() != Some(true)
                    || name.ends.len() != 2 || name.ends.iter().all(Vec::is_empty) { return Err(bad()); }
                name.split_junction = true;
            }
            if let Some(corner) = v.get("corner") {
                if i==0 || !matches!(kind,Kind::Sketch(_)) || !name.ends.is_empty() ||
                    version < super::sketch::PART_REFERENCES_SINCE { return Err(bad()); }
                let first = corner.get("first").and_then(Value::as_bool).ok_or_else(bad)?;
                let surfaces = corner.get("faces").and_then(Value::as_arr).ok_or_else(bad)?
                    .iter().map(read_surface).collect::<Option<Vec<_>>>().ok_or_else(bad)?;
                if surfaces.is_empty() { return Err(bad()); }
                name.set_corner(first,surfaces);
            }
            if let Some(piece) = v.get("piece") {
                if arity != 1 { return Err(bad()); }
                name.ends.push(piece.as_arr().ok_or_else(bad)?.iter().map(read_surface)
                    .collect::<Option<_>>().ok_or_else(bad)?);
            }
            if version >= super::FIXED_STOCK_SINCE {
                if let Some(side) = v.get("beside") {
                    let i = side.as_u64().and_then(|n| usize::try_from(n).ok()).ok_or_else(bad)?;
                    if arity != 1 || name.ends.first().and_then(|border| border.get(i)).is_none() { return Err(bad()); }
                    name.piece_beside = Some(i);
                }
            }
            if let Some(labels) = v.get("curve_labels") {
                let a = labels.as_arr().ok_or_else(bad)?;
                if !a.is_empty() && a.len() != arity {
                    return Err(bad());
                }
                name.curve_labels = a
                    .iter()
                    .map(|v| match v {
                        v if v.is_null() => Ok(None),
                        v if v.as_str().is_some() => Ok(v.as_str().map(str::to_owned)),
                        _ => Err(bad()),
                    })
                    .collect::<Result<_, _>>()?;
            }
            if let Some(v) = v.get("offset") {
                let [x, y] = v.as_arr().ok_or_else(bad)? else {
                    return Err(bad());
                };
                name.set_offset([
                    super::number(x).ok_or_else(bad)?,
                    super::number(y).ok_or_else(bad)?,
                ]);
            }
            if let Some(a) = v.get("anchor") {
                if version < 14 || name.offset().is_some() { return Err(bad()); }
                name.set_anchor(super::numbers(a).ok_or_else(bad)?);
            }
            if let Some(c) = v.get("centred") {
                if c.as_bool() != Some(true) || version < super::CENTRED_HOLE_SINCE
                    || !matches!(kind, Kind::Hole{..}) || list.len()!=1 || i!=0
                    || name.anchor().is_some() || name.offset().is_some() { return Err(bad()); }
                name.set_centred();
            }
            if matches!(kind,Kind::Hole{..}) && i>0 {
                let d=v.get("edge_distance").and_then(super::number).ok_or_else(bad)?;
                name.set_edge_distance(d);
            }
            Ok(Some(name))
        })
        .map(|name| name.unwrap_or_else(|_| {
            *repaired = true;
            None
        }))
        .collect();
    Ok(if names.iter().any(Option::is_some) {
        names
    } else {
        vec![]
    })
}

/// Earlier version-13 extrusions named a cap without identifying its island.
/// The single-outline case has one possible owner; ambiguous old picks retain their point.
pub(super) fn restore_cap_outlines(items: &mut [super::Item], indices: &HashMap<u64, usize>, notes: &mut Vec<String>) {
    let owners: HashMap<_, _> = items.iter().filter_map(|item| {
        let Kind::Extrude { sketch, .. } = item.kind else { return None };
        let Kind::Sketch(sketch) = &items[*indices.get(&sketch)?].kind else { return None };
        let outline = match sketch.outlines.as_slice() { [(id, _)] => Some(*id), _ => None };
        Some((item.id, outline))
    }).collect();
    let lofts: std::collections::HashSet<_> = items.iter().filter(|i| matches!(i.kind,Kind::Loft {..})).map(|i|i.id).collect();
    // What builds before 2026-12-01 wrote for a Loft's faces: caps as "top", "end" and the
    // like, and the sides of a Loft of equal sections as "side" along a curve; a copy's face
    // either as its source's or (from 2026-12-02) with the copy's instance added. None of them
    // has a parent that is a "section". The tag (v0.34.4) wrote a section cap with its section
    // and nothing for a side; a side this build writes names its section too (N-334). So a name
    // on a Loft is old where no parent of it is a "section", whatever else it carries (the
    // instances of copies, a copy of a copy): what the old forms share, not the new forms'
    // shape (N-341).
    fn old_loft(f: &SurfaceName, lofts:&std::collections::HashSet<u64>) -> bool {
        (lofts.contains(&f.item) && !f.parents.iter().any(|p| p.role == "section"))
            || f.parents.iter().any(|p|old_loft(p,lofts))
    }
    fn upgrade(f: &mut SurfaceName, owners: &HashMap<u64, Option<u64>>) -> bool {
        if f.parents.is_empty() && matches!(f.role.as_str(), "top" | "bottom") {
            if let Some(id) = owners.get(&f.item) {
                let Some(id) = id else { return false };
                f.set_cap_outline(*id);
            }
        } else if !f.parents.iter_mut().all(|p| upgrade(p, owners)) { return false; }
        true
    }
    for item in items {
        // Only the original point-picked finishing features have a stored-point fallback.
        // Later references need their identity even when it no longer resolves.
        if !matches!(&item.kind, Kind::Fillet { .. } | Kind::Chamfer { .. } | Kind::Shell { .. })
            && !(matches!(&item.kind, Kind::Hole { .. }) && item.pick_names.len() == 1) {
            continue;
        }
        let mut repaired = false;
        let mut legacy_loft = false;
        for pick in &mut item.pick_names {
            if let Some(n) = pick {
                if n.faces.iter().chain(n.ends.iter().flatten()).any(|f|old_loft(f,&lofts)) {
                    *pick=None;
                    legacy_loft=true;
                    continue;
                }
                if !n.faces.iter_mut().chain(n.ends.iter_mut().flatten()).all(|f| upgrade(f, &owners)) {
                    *pick = None;
                    repaired = true;
                }
            }
        }
        if repaired {
            notes.push(format!("{} uses its stored point because its saved name does not identify a sketch outline", item.name));
        }
        if legacy_loft {
            notes.push(format!("{} uses its stored point because its old loft name does not identify a section",item.name));
        }
        if repaired || legacy_loft {
            if item.pick_names.iter().all(Option::is_none) { item.pick_names.clear(); }
        }
    }
}
