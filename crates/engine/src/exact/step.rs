//! ISO 10303-21, AP214 advanced B-rep. Each root is committed only after its shells close.
mod geometry;
mod topology;

use crate::{MeshEngine, Solid, P3};
use makepad_csg_brep_model::BrepError;

pub(super) const TOL: f64 = 1e-5;
type Result<T> = std::result::Result<T, BrepError>;
fn invalid(message: &str) -> BrepError {
    BrepError::Input(message.to_owned())
}

pub(super) fn number(x: f64) -> String {
    // Rust's shortest round-tripping decimal, with a STEP REAL decimal point.
    let s = x.to_string();
    if s.contains('.') {
        s
    } else {
        format!("{s}.")
    }
}

pub(super) fn string(text: &str) -> String {
    let mut out = String::from("'");
    for c in text.chars() {
        match c {
            '\'' => out.push_str("''"),
            '\\' => out.push_str("\\\\"),
            ' '..='~' => out.push(c),
            c if (c as u32) <= 0xffff => out.push_str(&format!("\\X2\\{:04X}\\X0\\", c as u32)),
            c => out.push_str(&format!("\\X4\\{:08X}\\X0\\", c as u32)),
        }
    }
    out.push('\'');
    out
}
fn list(values: impl IntoIterator<Item = String>) -> String {
    format!("({})", values.into_iter().collect::<Vec<_>>().join(","))
}
fn refs(ids: &[usize]) -> String {
    list(ids.iter().map(|i| format!("#{i}")))
}
fn logical(value: bool) -> &'static str {
    if value {
        ".T."
    } else {
        ".F."
    }
}

struct Records {
    base: usize,
    rows: Vec<String>,
    matrix: [[f64; 4]; 3],
}

impl Records {
    fn entity(&mut self, rhs: String) -> usize {
        self.rows.push(rhs);
        self.base + self.rows.len()
    }
    fn xyz(&mut self, p: P3, point: bool) -> Result<usize> {
        let mut placed = [0.; 3];
        for (coord, row) in placed.iter_mut().zip(self.matrix) {
            let local = row[0] * p[0] + row[1] * p[1] + row[2] * p[2];
            let offset = if point { row[3] } else { 0. };
            *coord = local + offset;
            // TwoSum gives the lost low bits even when the translation swallows
            // an entire local feature. Keep this below the file's uncertainty.
            let hi = *coord - local;
            let lost = (local - (*coord - hi)) + (offset - hi);
            if lost.abs() > TOL / 4. {
                return Err(invalid(
                    "This placement loses STEP precision. Move the part nearer the origin",
                ));
            }
        }
        let p = placed;
        if !p.into_iter().all(f64::is_finite) {
            return Err(invalid("A STEP coordinate is not finite"));
        }
        let name = if point {
            "CARTESIAN_POINT"
        } else {
            "DIRECTION"
        };
        Ok(self.entity(format!("{name}('',{})", list(p.map(number)))))
    }
    fn axis(&mut self, p: P3, z: P3, x: P3) -> Result<usize> {
        let (p, z, x) = (self.xyz(p, true)?, self.xyz(z, false)?, self.xyz(x, false)?);
        Ok(self.entity(format!("AXIS2_PLACEMENT_3D('',#{p},#{z},#{x})")))
    }
}

/// A root can be omitted for a failed build, for a verified approximate result, or because
/// the body built would not be read back as itself.
#[derive(Clone, Debug)]
pub enum StepOmission {
    Failed(crate::BuildError),
    Approximate(String),
    /// The body built, but what would be written is refused: Solid's reader would refuse it,
    /// or read another body. Nothing of it is written. The words say why in full: a caller puts
    /// the part's name before them, never a feature's (review AE, finding 1).
    Refused(String),
}

impl std::fmt::Display for StepOmission {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Failed(error) => error.fmt(f),
            Self::Approximate(reason) => write!(f, "approximate: {reason}"),
            Self::Refused(words) => f.write_str(words),
        }
    }
}

#[derive(Debug)]
pub enum StepError {
    Omitted(StepOmission),
    Encoding(String),
}
impl std::fmt::Display for StepError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Omitted(omission) => omission.fmt(f),
            Self::Encoding(s) => f.write_str(s),
        }
    }
}
impl std::error::Error for StepError {}

/// A single millimetre STEP file. A rejected root leaves previously added solids intact.
#[derive(Default)]
pub struct StepFile {
    rows: Vec<String>,
    solids: Vec<usize>,
    product: Option<String>,
    /// A writer made wrong on purpose ([`StepFile::deliberately_wrong`]), for the tests of the
    /// read-back check.
    wrong: Option<fn(&mut [String])>,
}

/// What the read-back check found different between a body and the solids read back from its
/// records: the count of solids, then the volume, then the area, each within 1e-6 relative (the
/// figure the engine's own round-trip test holds the reader to). `None` when they agree.
pub fn read_back_differs(written: (f64, f64, usize), read: (f64, f64, usize)) -> Option<String> {
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-6 * b.abs();
    let (volume, area, solids) = written;
    if read.2 != solids {
        Some(format!("{} solids where {solids} were written", read.2))
    } else if !near(read.0, volume) {
        Some(format!("{:.6} mm³ where the body measures {volume:.6} mm³", read.0))
    } else if !near(read.1, area) {
        Some(format!("{:.6} mm² of surface where the body has {area:.6} mm²", read.1))
    } else {
        None
    }
}

/// The importer's "face #N" for a file numbered from 1, as numbered `base` rows later.
fn renumber_faces(words: &str, base: usize) -> String {
    let mut out = String::new();
    let mut rest = words;
    while let Some(i) = rest.find("face #") {
        out.push_str(&rest[..i + 6]);
        rest = &rest[i + 6..];
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        match digits.parse::<usize>() {
            Ok(n) => out.push_str(&(n + base).to_string()),
            Err(_) => out.push_str(&digits),
        }
        rest = &rest[digits.len()..];
    }
    out.push_str(rest);
    out
}

impl StepFile {
    /// A file whose writer is wrong on purpose: `wrong` changes the records written for every
    /// body added, before they are read back. Only for the tests of the read-back check.
    #[doc(hidden)]
    pub fn deliberately_wrong(wrong: fn(&mut [String])) -> Self {
        Self { wrong: Some(wrong), ..Self::default() }
    }

    /// Name the file's one product, which holds every solid added. Without a name it is "Solid".
    pub fn set_product(&mut self, name: &str) {
        self.product = Some(name.to_owned());
    }

    /// Build the same final recipe used for display. Returns its accepted volume and area.
    pub fn add(
        &mut self,
        name: &str,
        solid: &Solid,
        position: P3,
        rotation: P3,
    ) -> std::result::Result<(f64, f64), StepError> {
        // The source of an untouched imported item is already a checked millimetre B-rep.
        // Copy its entity graph, remapping references and naming the root in this product.
        let mut source = solid;
        while let Solid::Tagged { solid, .. } = source {
            source = solid;
        }
        if position == [0.; 3] && rotation == [0.; 3] {
            let body = match source {
                Solid::Imported(body) => Some(body),
                Solid::Embedded(source) => Some(source.body().map_err(StepError::Encoding)?),
                _ => None,
            };
            if let Some(body) = body {
                let (rows, root) = body.records(self.rows.len(), name).map_err(StepError::Encoding)?;
                self.rows.extend(rows);
                self.solids.push(root);
                return Ok((body.volume(), body.area()));
            }
        }
        let matrix = crate::placement_matrix(position, rotation);
        let mut engine = MeshEngine::new();
        // The same recipe with the same CPU as the display's exact build.
        if let Some(exact) = &mut engine.exact {
            exact.exchange_steps = Some(Vec::new());
        }
        let mesh = engine.build_within(solid, crate::mesh_engine::LAST_ALLOWANCE)
        .map_err(|e| StepError::Omitted(StepOmission::Failed(e)))?;
        if !mesh.exact {
            let reason = mesh
                .approximation_reason()
                .unwrap_or("only approximate geometry is available");
            return Err(StepError::Omitted(StepOmission::Approximate(reason.into())));
        }
        let exact = engine
            .exact
            .as_mut()
            .ok_or_else(|| StepError::Encoding("The exact body is unavailable".into()))?;
        let steps = exact
            .exchange_steps
            .take()
            .ok_or_else(|| StepError::Encoding("The exact build recipe is unavailable".into()))?;
        let base = self.rows.len();
        let name = string(name);
        let (rows, solids, alone) = exact
            .worker
            .read_body(steps, move |k, b| {
                let mut records = Records {
                    base,
                    rows: Vec::new(),
                    matrix,
                };
                let solids = topology::body(&mut records, k, b, &name)?;
                // The same records numbered from 1, as a file of their own, to read back.
                let mut first = Records { base: 0, rows: Vec::new(), matrix };
                let roots = topology::body(&mut first, k, b, &name)?;
                Ok((records.rows, solids, (first.rows, roots)))
            })
            .map_err(|e| StepError::Encoding(e.message))?;
        let (mut rows, (mut alone_rows, roots)) = (rows, alone);
        if let Some(wrong) = self.wrong {
            wrong(&mut rows);
            wrong(&mut alone_rows);
        }
        // A file we write is one we can read (review of v0.34, by-hand session 8): each solid is
        // read back as the importer will read it, and one that would be refused is not written.
        // The importer's words name the face, numbered as in the file this export writes. What
        // is read back is the body written: the same count of solids, volume and area (step2).
        let written = roots.len();
        let mut read = (0., 0., 0);
        for root in roots {
            let text = Self::from_source_rows(alone_rows.clone(), root).map_err(StepError::Encoding)?;
            match crate::import_step(&text).and_then(|i| if i.bodies.is_empty() { Err(i.omitted.join("; ")) } else { Ok(i) }) {
                Ok(back) => {
                    for (_, body) in &back.bodies {
                        read.0 += body.volume();
                        read.1 += body.area();
                    }
                    read.2 += back.bodies.len();
                }
                Err(e) => {
                    let words = renumber_faces(&e, base);
                    return Err(StepError::Omitted(StepOmission::Refused(format!(
                        "it would not read back from STEP ({words}). Nothing of it was written"
                    ))));
                }
            }
        }
        if let Some(words) = read_back_differs((mesh.volume, mesh.area, written), read) {
            return Err(StepError::Omitted(StepOmission::Refused(format!(
                "it read back from STEP as another body ({words}). Nothing of it was written"
            ))));
        }
        self.rows.extend(rows);
        self.solids.extend(solids);
        Ok((mesh.volume, mesh.area))
    }

    pub(super) fn from_source_rows(rows: Vec<String>, root: usize) -> std::result::Result<String, String> {
        let file = Self { rows, solids: vec![root], product: None, wrong: None };
        let bytes = file.finish_with_stamp("1970-01-01T00:00:00Z")?;
        String::from_utf8(bytes).map_err(|e| e.to_string())
    }

    /// Store one validated input solid in the same millimetre representation as an export.
    pub(super) fn source(
        k: &makepad_csg_brep::kernel::Kernel, body: &mut makepad_csg_brep_model::ops::Body, name: &str,
    ) -> std::result::Result<String, String> {
        let mut r = Records { base: 0, rows: Vec::new(), matrix: crate::placement_matrix([0.; 3], [0.; 3]) };
        let solids = topology::body(&mut r, k, body, &string(name)).map_err(|e| e.to_string())?;
        let [root] = solids[..] else {
            return Err("Imported geometry has more than one material region".into());
        };
        Self::from_source_rows(r.rows, root)
    }

    /// Each disconnected material region is a separate STEP solid, even within one tree item.
    pub fn body_count(&self) -> usize {
        self.solids.len()
    }

    /// Complete the product, its representation context and the Part 21 envelope.
    pub fn finish(self) -> std::result::Result<Vec<u8>, String> {
        let now = makepad_civil_time::utc(makepad_civil_time::now_secs());
        self.finish_with_stamp(&format!("{}T{}Z", makepad_civil_time::format_iso(now.day_number()), now.hms()))
    }

    fn finish_with_stamp(self, stamp: &str) -> std::result::Result<Vec<u8>, String> {
        if self.solids.is_empty() {
            return Err("No visible exact bodies to export.".into());
        }
        let product = string(self.product.as_deref().unwrap_or("Solid"));
        let mut r = Records {
            rows: self.rows,
            base: 0,
            matrix: crate::placement_matrix([0.; 3], [0.; 3]),
        };
        let mm = r.entity("(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.))".into());
        let rad = r.entity("(NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.))".into());
        let sr = r.entity("(NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT())".into());
        let tol = r.entity(format!(
            "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE({}),#{mm},'distance_accuracy_value','')",
            number(TOL)
        ));
        let context=r.entity(format!("(GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{tol})) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{mm},#{rad},#{sr})) REPRESENTATION_CONTEXT('','3D'))"));
        let app = r.entity("APPLICATION_CONTEXT('automotive design')".into());
        r.entity(format!("APPLICATION_PROTOCOL_DEFINITION('international standard','automotive_design',2000,#{app})"));
        let pc = r.entity(format!("PRODUCT_CONTEXT('',#{app},'mechanical')"));
        let p = r.entity(format!("PRODUCT({product},{product},'',(#{pc}))"));
        let form = r.entity(format!("PRODUCT_DEFINITION_FORMATION('','',#{p})"));
        let dc = r.entity(format!(
            "PRODUCT_DEFINITION_CONTEXT('part definition',#{app},'design')"
        ));
        let def = r.entity(format!("PRODUCT_DEFINITION('design','',#{form},#{dc})"));
        let shape = r.entity(format!("PRODUCT_DEFINITION_SHAPE('','',#{def})"));
        let mut items = vec![r
            .axis([0.; 3], [0., 0., 1.], [1., 0., 0.])
            .map_err(|e| e.to_string())?];
        items.extend(self.solids);
        let rep = r.entity(format!(
            "ADVANCED_BREP_SHAPE_REPRESENTATION('',{},#{context})",
            refs(&items)
        ));
        r.entity(format!("SHAPE_DEFINITION_REPRESENTATION(#{shape},#{rep})"));
        let mut out=format!("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('Solid exact bodies'),'2;1');\nFILE_NAME('','{stamp}',(''),(''),'Solid','Solid','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\nDATA;\n");
        use std::fmt::Write;
        for (i, row) in r.rows.into_iter().enumerate() {
            writeln!(out, "#{}={row};", i + 1).unwrap();
        }
        out.push_str("ENDSEC;\nEND-ISO-10303-21;\n");
        Ok(out.into_bytes())
    }
}
