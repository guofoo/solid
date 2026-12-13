use super::*;
use std::collections::{HashMap, HashSet};

pub(super) fn curve_kind(curve: Curve) -> &'static str {
    match curve {
        Curve::Line { .. } => "Line",
        Curve::Circle { .. } => "Circle",
        Curve::Arc { .. } => "Arc",
    }
}
pub(super) fn dimension_kind(c: Constraint) -> Option<&'static str> {
    use Constraint::*;
    Some(match c {
        Length(..) => "Length",
        Distance(..) => "Distance",
        DistanceToLine(..) => "Distance to line",
        DistanceToRound(..) => "Distance to rim",
        Radius(..) => "Radius",
        Diameter(..) | DiameterToLine(..) => "Diameter",
        Angle(..) => "Angle",
        _ => return None,
    })
}

// A display number belongs to its entity until deletion. Older files have only ids:
// their monotonic allocation order supplies the original order within each kind.
fn assign(entities: impl Iterator<Item = (u32, &'static str)>, numbers: &mut BTreeMap<u32, u32>) -> Result<(), String> {
    let live: BTreeMap<_, _> = entities.collect();
    numbers.retain(|id, _| live.contains_key(id));
    let mut last = HashMap::<_, u32>::new();
    let mut used = HashSet::new();
    for (&id, &n) in numbers.iter() {
        let kind = live[&id];
        if n == 0 || !used.insert((kind, n)) {
            return Err(format!("Invalid or duplicate display name {kind} {n}."));
        }
        let max = last.entry(kind).or_default();
        *max = (*max).max(n);
    }
    for (id, kind) in live {
        if let std::collections::btree_map::Entry::Vacant(entry) = numbers.entry(id) {
            let n = last.entry(kind).or_default();
            *n = n.checked_add(1).ok_or_else(|| format!("No {kind} numbers left."))?;
            entry.insert(*n);
        }
    }
    Ok(())
}
impl Sketch {
    /// Last numbers in use, for naming sides of a chain before it is committed.
    pub fn last_line_and_arc_numbers(&self) -> (u32, u32) {
        let mut last = (0, 0);
        for &(id, curve) in &self.curves {
            let Some(&n) = self.curve_numbers.get(&id) else { continue };
            match curve {
                Curve::Line { .. } => last.0 = last.0.max(n),
                Curve::Arc { .. } => last.1 = last.1.max(n),
                Curve::Circle { .. } => {}
            }
        }
        last
    }

    pub(super) fn assign_names(&mut self) -> Result<(), String> {
        assign(self.inputs.curves.iter().map(|&(id, c)| (id, curve_kind(c))), &mut self.curve_numbers)?;
        assign(
            self.inputs.constraints.iter().filter_map(|&(id, c)| Some((id, dimension_kind(c)?))),
            &mut self.dimension_numbers,
        )
    }
}
