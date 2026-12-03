//! Fixed local references. A sketch allocates them only when a relation needs one.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SketchDatum {
    Origin,
    HorizontalAxis,
    VerticalAxis,
}

impl SketchDatum {
    pub const ALL: [Self; 3] = [Self::Origin, Self::HorizontalAxis, Self::VerticalAxis];

    pub fn name(self) -> &'static str {
        match self {
            Self::Origin => "Origin",
            Self::HorizontalAxis => "Horizontal axis",
            Self::VerticalAxis => "Vertical axis",
        }
    }

    pub fn line(self) -> Option<[P2; 2]> {
        match self {
            Self::Origin => None,
            Self::HorizontalAxis => Some([[-1., 0.], [1., 0.]]),
            Self::VerticalAxis => Some([[0., -1.], [0., 1.]]),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Datums {
    origin: Option<PointId>,
    axes: [Option<(CurveId, [PointId; 2])>; 2],
}

impl Sketch {
    pub fn is_datum_point(&self, id: PointId) -> bool {
        self.datums.origin == Some(id)
            || self
                .datums
                .axes
                .iter()
                .flatten()
                .any(|(_, ends)| ends.contains(&id))
    }

    pub fn datum_axis(&self, id: CurveId) -> Option<SketchDatum> {
        self.datums.axes.iter().enumerate().find_map(|(i, axis)| {
            axis.filter(|(curve, _)| *curve == id)
                .map(|_| SketchDatum::ALL[i + 1])
        })
    }

    pub fn point_datum(&self, id: PointId) -> Option<SketchDatum> {
        if self.datums.origin == Some(id) { return Some(SketchDatum::Origin); }
        self.datums.axes.iter().enumerate().find_map(|(i, axis)| {
            axis.filter(|(_, ends)| ends.contains(&id)).map(|_| SketchDatum::ALL[i + 1])
        })
    }

    pub fn datum_fix(&self, constraint: Constraint) -> bool {
        matches!(constraint, Constraint::Fix(id) if self.is_datum_point(id))
    }

    pub(crate) fn datum_ids(&self) -> [Option<u32>; 3] {
        [
            self.datums.origin,
            self.datums.axes[0].map(|a| a.0),
            self.datums.axes[1].map(|a| a.0),
        ]
    }

    pub(super) fn discard_unused_datums(&mut self, revolve_axis: Option<CurveId>) {
        use std::collections::HashSet;

        let referenced = |points: &HashSet<PointId>, curves: &HashSet<CurveId>| {
            self.constraints.iter().any(|&(_, c)| {
                !matches!(c, Constraint::Fix(_)) && super::loops::uses_removed(c, points, curves)
            })
        };
        let origin = self
            .datums
            .origin
            .filter(|&id| !referenced(&HashSet::from([id]), &HashSet::new()));
        let axes = self.datums.axes.map(|axis| {
            axis.filter(|&(id, ends)| {
                Some(id) != revolve_axis && !referenced(&HashSet::from(ends), &HashSet::from([id]))
            })
        });

        if let Some(id) = origin {
            self.datums.origin = None;
            self.points.retain(|&(point, _)| point != id);
            self.constraints.retain(|&(_, c)| c != Constraint::Fix(id));
        }
        let mut removed = HashSet::new();
        for (slot, axis) in self.datums.axes.iter_mut().zip(axes) {
            if let Some((id, _)) = axis {
                *slot = None;
                self.guides.remove(&id);
                self.construction.remove(&id);
                removed.insert(id);
            }
        }
        if !removed.is_empty() {
            self.remove_curves(&removed);
        }
    }

    pub(crate) fn read_datums(&mut self, ids: [Option<u32>; 3]) -> Result<(), String> {
        let bad = || "has an invalid sketch datum".to_owned();
        let fixed = |id| {
            self.constraints
                .iter()
                .any(|(_, c)| *c == Constraint::Fix(id))
        };
        let check = |id, at| {
            if self.point(id)? == at && fixed(id) {
                Ok(())
            } else {
                Err(bad())
            }
        };
        if let Some(id) = ids[0] {
            check(id, [0.; 2])?;
        }
        let mut axes = [None; 2];
        for (i, id) in ids.into_iter().skip(1).enumerate() {
            let Some(id) = id else { continue };
            let Some(Curve::Line { a, b }) = self.curve(id) else {
                return Err(bad());
            };
            if !self.guides.contains(&id) || self.is_part_curve(id) {
                return Err(bad());
            }
            let [start, end] = SketchDatum::ALL[i + 1].line().unwrap();
            check(a, start)?;
            check(b, end)?;
            axes[i] = Some((id, [a, b]));
        }
        self.datums = Datums {
            origin: ids[0],
            axes,
        };
        for &(id, curve) in &self.curves {
            if self.datum_axis(id).is_none()
                && super::loops::curve_points(curve).any(|p| self.is_datum_point(p))
            {
                return Err(bad());
            }
        }
        Ok(())
    }
}

impl Sketch {
    pub(super) fn ensure_datum(&mut self, datum: SketchDatum, ids: &mut SketchIds) -> Result<u32, String> {
        let index = datum as usize;
        if let Some(id) = self.datum_ids()[index] {
            return Ok(id);
        }
        let mut fixed = |at| {
            let p = self.add_point(at, ids)?;
            self.add_constraint(Constraint::Fix(p), ids)?;
            Ok::<_, String>(p)
        };
        if let Some([a, b]) = datum.line() {
            let [a, b] = [fixed(a)?, fixed(b)?];
            let curve = self.add_curve(Curve::Line { a, b }, ids)?;
            self.construction.insert(curve);
            self.guides.insert(curve);
            self.datums.axes[index - 1] = Some((curve, [a, b]));
            Ok(curve)
        } else {
            let p = fixed([0.; 2])?;
            self.datums.origin = Some(p);
            Ok(p)
        }
    }
}

impl Document {
    /// Materialize a fixed reference within a staged sketch edit. The ID is a point for
    /// Origin and a curve for either axis. One edit may use several of these references.
    pub fn sketch_datum(&mut self, sketch: ItemId, datum: SketchDatum) -> Result<u32, String> {
        self.edit_sketch(sketch, None, |s, ids| s.ensure_datum(datum, ids)).map(|(id, _)| id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removing_the_last_datum_relation_restores_the_older_file_version_in_one_edit() {
        let mut doc = Document::new();
        let id = doc.add_sketch(Plane::Xy);
        doc.sketch_add(
            id,
            Outline::Rect {
                center: [20., 12.],
                size: [10., 8.],
            },
        )
        .unwrap();
        let origin = doc.sketch_datum(id, SketchDatum::Origin).unwrap();
        let first = doc.sketch(id).unwrap().outlines[0].1[0];
        let distance = doc
            .sketch_constrain(id, Constraint::DistanceToLine(origin, first, 8.))
            .unwrap();
        assert!(doc.to_json().contains(r#""version": 26"#));
        assert!(doc.sketch_unconstrain(id, distance));
        assert!(doc.to_json().contains(r#""version": 10"#));
        assert!(doc.undo());
        assert!(doc.to_json().contains(r#""version": 26"#));
    }

    #[test]
    fn fixed_datums_centre_a_rectangle_and_round_trip_without_joining_its_outline() {
        let mut doc = Document::new();
        let id = doc.add_sketch(Plane::Xy);
        let outline = doc
            .sketch_add(
                id,
                Outline::Rect {
                    center: [2., 3.],
                    size: [100., 70.],
                },
            )
            .unwrap();
        assert!(doc.to_json().contains("\"version\": 10"));
        let origin = doc.sketch_datum(id, SketchDatum::Origin).unwrap();
        let horizontal = doc.sketch_datum(id, SketchDatum::HorizontalAxis).unwrap();
        let vertical = doc.sketch_datum(id, SketchDatum::VerticalAxis).unwrap();
        let edges = doc.sketch(id).unwrap().outlines[0].1.clone();
        let left = edges[3];
        let bottom = edges[0];
        for c in [
            Constraint::Horizontal(bottom),
            Constraint::Vertical(edges[1]),
            Constraint::Horizontal(edges[2]),
            Constraint::Vertical(left),
        ] {
            assert!(doc.sketch_constrain(id, c).unwrap_err().contains("redundant"));
        }
        for c in [
            Constraint::Length(bottom, 100.),
            Constraint::Length(left, 70.),
            Constraint::DistanceToLine(origin, left, 50.),
            Constraint::DistanceToLine(origin, bottom, 35.),
        ] {
            doc.sketch_constrain(id, c).unwrap();
        }
        assert_eq!(doc.sketch_state(id).unwrap().freedom, 0);
        let [[lo, lb], [hi, hb]] = doc.sketch_outline(id, outline).unwrap().bounds();
        assert!(
            (lo + 50.).abs() < 1e-7
                && (hi - 50.).abs() < 1e-7
                && (lb + 35.).abs() < 1e-7
                && (hb - 35.).abs() < 1e-7
        );
        let s = doc.sketch(id).unwrap();
        assert!(!s.outlines[0].1.contains(&horizontal) && !s.outlines[0].1.contains(&vertical));
        assert!(doc.sketch_remove_curve(id, vertical).is_err());
        let saved = doc.to_json();
        assert!(saved.contains("\"version\": 26"));
        assert_eq!(Document::from_json(&saved).unwrap().to_json(), saved);
    }
}
