use super::{number, numbers, Value};
use crate::{PlaneFace, PlaneLink, PlaneSupport, ReferencePlane};
use solid_engine::{FaceGrid, Plane};
use std::fmt::Write as _;

pub(super) const SINCE: u64 = 19;

fn tag(plane: Plane) -> &'static str {
    match plane {
        Plane::Xy => "xy",
        Plane::Xz => "xz",
        Plane::Yz => "yz",
    }
}

fn read_tag(value: &Value, field: &str) -> Result<Plane, String> {
    match value.get(field).and_then(Value::as_str) {
        Some("xy") => Ok(Plane::Xy),
        Some("xz") => Ok(Plane::Xz),
        Some("yz") => Ok(Plane::Yz),
        _ => Err("needs a base plane of xy, xz or yz".into()),
    }
}

pub(super) fn write(out: &mut String, plane: &ReferencePlane) {
    let _ = write!(out, r#"      "plane": {{"offset": {:?}, "#, plane.offset);
    if let PlaneSupport::Base(base) = plane.support {
        let _ = writeln!(out, r#""base": "{}"}},"#, tag(base));
    } else {
        let _ = write!(out, r#""faces": ["#);
        for (i, face) in plane.support.faces().iter().enumerate() {
            if i != 0 {
                out.push_str(", ");
            }
            let _ = write!(
                out,
                r#"{{"body": {}, "base": "{}", "origin": {:?}, "u": {:?}, "normal": {:?}}}"#,
                face.target,
                tag(face.plane),
                face.grid.origin,
                face.grid.u,
                face.grid.normal
            );
        }
        out.push_str("]},\n");
    }
}

pub(super) fn read(value: &Value) -> Result<ReferencePlane, String> {
    let offset = value
        .get("offset")
        .and_then(number)
        .ok_or("needs a finite plane distance")?;
    let support = if let Some(faces) = value.get("faces") {
        if value.get("base").is_some() {
            return Err("a plane needs either a base or faces".into());
        }
        let face = |f: &Value| -> Result<PlaneFace, String> {
            let grid = FaceGrid {
                origin: f
                    .get("origin")
                    .and_then(numbers)
                    .ok_or("needs a plane face origin")?,
                u: f.get("u")
                    .and_then(numbers)
                    .ok_or("needs a plane face horizontal axis")?,
                normal: f
                    .get("normal")
                    .and_then(numbers)
                    .ok_or("needs a plane face normal")?,
            };
            if !grid.is_valid() {
                return Err("needs a valid plane face grid".into());
            }
            Ok(PlaneFace {
                target: f
                    .get("body")
                    .and_then(Value::as_u64)
                    .ok_or("needs a plane face body id")?,
                grid,
                plane: read_tag(f, "base")?,
            })
        };
        match faces.as_arr().ok_or("needs a plane face list")? {
            [a] => PlaneSupport::Face(face(a)?),
            [a, b] if offset == 0. => PlaneSupport::Midway([face(a)?, face(b)?]),
            _ => return Err("needs one face, or two faces and zero distance".into()),
        }
    } else {
        PlaneSupport::Base(read_tag(value, "base")?)
    };
    Ok(ReferencePlane { support, offset })
}

pub(super) fn write_link(out: &mut String, link: PlaneLink) {
    let _ = writeln!(
        out,
        r#"      "plane_link": {{"plane": {}, "separate": {}}},"#,
        link.plane, link.separate
    );
}

pub(super) fn read_link(value: &Value) -> Result<PlaneLink, String> {
    Ok(PlaneLink {
        plane: value
            .get("plane")
            .and_then(Value::as_u64)
            .ok_or("needs a plane reference id")?,
        separate: value
            .get("separate")
            .and_then(Value::as_bool)
            .ok_or("needs a separate-body flag")?,
    })
}
