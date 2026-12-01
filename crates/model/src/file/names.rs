//! File version 13. Persist document IDs and generating roles, never kernel indices.
use super::{quoted, Kind, Value};
use solid_engine::{PickName, SurfaceName};

pub(super) const SINCE: u64 = 13;

fn surface(f: &SurfaceName) -> String {
    let mut fields = format!(r#""item":{},"role":{}"#, f.item, quoted(&f.role));
    if let Some(id) = f.curve {
        fields.push_str(&format!(r#","curve":{id}"#));
    }
    if !f.parents.is_empty() {
        fields.push_str(&format!(
            r#","parents":[{}]"#,
            f.parents.iter().map(surface).collect::<Vec<_>>().join(",")
        ));
    }
    format!("{{{fields}}}")
}

pub(super) fn write(names: &[Option<PickName>]) -> String {
    names
        .iter()
        .map(|n| match n {
            None => "null".into(),
            Some(n) => {
                let offset = n
                    .offset()
                    .map(|p| format!(r#","offset":{p:?}"#))
                    .unwrap_or_default();
                let ends = if n.ends.is_empty() {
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
                    format!(r#","ends":[{a}]"#)
                };
                let labels = n
                    .curve_labels
                    .iter()
                    .map(|s| s.as_deref().map(quoted).unwrap_or_else(|| "null".into()))
                    .collect::<Vec<_>>()
                    .join(",");
                format!(
                    r#"{{"faces":[{}],"description":{},"curve_labels":[{labels}]{ends}{offset}}}"#,
                    n.faces.iter().map(surface).collect::<Vec<_>>().join(","),
                    quoted(&n.description)
                )
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn read_surface(v: &Value, depth: usize) -> Option<SurfaceName> {
    if depth > 32 {
        return None;
    }
    let item = v.get("item")?.as_u64().filter(|id| *id > 0)?;
    let role = v.get("role")?.as_str()?.to_string();
    let curve = match v.get("curve") {
        None => None,
        Some(v) => Some(u32::try_from(v.as_u64()?).ok()?),
    };
    let parents = match v.get("parents") {
        None => vec![],
        Some(Value::Arr(a)) => a
            .iter()
            .map(|v| read_surface(v, depth + 1))
            .collect::<Option<Vec<_>>>()?,
        _ => return None,
    };
    Some(SurfaceName {
        item,
        role,
        curve,
        parents,
    })
}

pub(super) fn read(
    item: &Value,
    kind: &Kind,
    version: u64,
) -> Result<Vec<Option<PickName>>, String> {
    let Some(value) = item.get("pick_names").filter(|_| version >= SINCE) else {
        return Ok(vec![]);
    };
    let bad = || "has invalid named picks".to_string();
    let Value::Arr(list) = value else {
        return Err(bad());
    };
    let (count, arity) = match kind {
        Kind::Fillet { edges, .. } | Kind::Chamfer { edges, .. } => (edges.len(), 2),
        Kind::Hole { .. } | Kind::Shell { open: Some(_), .. } => (1, 1),
        _ => return Err(bad()),
    };
    if list.len() != count {
        return Err(bad());
    }
    let names = list
        .iter()
        .map(|v| {
            if let Value::Null = v {
                return Ok(None);
            }
            let Some(Value::Arr(faces)) = v.get("faces") else {
                return Err(bad());
            };
            if faces.len() != arity {
                return Err(bad());
            }
            let faces = faces
                .iter()
                .map(|f| read_surface(f, 0))
                .collect::<Option<_>>()
                .ok_or_else(bad)?;
            let description = v
                .get("description")
                .and_then(Value::as_str)
                .ok_or_else(bad)?
                .to_string();
            let mut name = PickName::new(faces, description);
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
                            .map(|f| read_surface(f, 0))
                            .collect::<Option<_>>()
                            .ok_or_else(bad)?,
                    );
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
                        Value::Null => Ok(None),
                        Value::Str(s) => Ok(Some(s.clone())),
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
            Ok(Some(name))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(if names.iter().any(Option::is_some) {
        names
    } else {
        vec![]
    })
}
