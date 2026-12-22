//! Cuts and joins built from triangles: what Makepad's mesh boolean is given, and a check of
//! what it gives back.
//!
//! The boolean cannot take as one operand two closed shells that touch along a line (two holes
//! of one sketch that touch): given a 60 x 6 x 40 plate and two touching 10 mm holes as one
//! tool it dropped the plate's whole top and bottom, and the open mesh that was left read
//! "about 8,972 mm3" where the part is 13,457.5. So such a tool is applied in groups that do
//! not touch, one after another, and every result is held to what its stock and tools allow.

use crate::{BuildError, Solid};
use makepad_csg_graph as csg;

/// The pieces of a cut's or a join's tool that the mesh boolean takes one after another:
/// an extrusion whose outlines touch at points, split into groups that do not touch. `None`
/// for any other tool, which goes in whole. The tool's own placement and name go with each piece.
pub(crate) fn touching_pieces(tool: &Solid, stop: &dyn Fn() -> bool) -> Result<Option<Vec<Solid>>, BuildError> {
    Ok(match tool {
        Solid::Tagged { tag, solid } => touching_pieces(solid, stop)?.map(|pieces| {
            pieces.into_iter().map(|s| Solid::Tagged { tag: tag.clone(), solid: Box::new(s) }).collect()
        }),
        Solid::Placed { solid, position, rotation } => touching_pieces(solid, stop)?.map(|pieces| {
            pieces.into_iter().map(|s| Solid::Placed { solid: Box::new(s), position: *position, rotation: *rotation }).collect()
        }),
        // An extrusion trimmed to a face (Up to Face): each piece trimmed the same.
        Solid::Boolean { mode: crate::BoolMode::Intersection, a, tools } => touching_pieces(a, stop)?.map(|pieces| {
            pieces.into_iter().map(|s| Solid::Boolean { mode: crate::BoolMode::Intersection, a: Box::new(s), tools: tools.clone() }).collect()
        }),
        Solid::Extrude { profile, plane, height, both } =>profile.touching_groups(stop)?.map(|groups| {
            groups.into_iter().map(|profile| Solid::Extrude { profile, plane: *plane, height: *height, both: *both }).collect()
        }),
        Solid::DraftedExtrude { profile, plane, height, both, draft } => profile.touching_groups(stop)?.map(|groups| {
            groups.into_iter().map(|profile| Solid::DraftedExtrude { profile, plane: *plane, height: *height, both: *both, draft: *draft }).collect()
        }),
        _ => None,
    })
}

/// What a cut, a join or an intersection of meshes can hold, from the volumes of its stock and
/// tools: a cut no more than the stock and no less than the stock less every tool; a join no
/// less than the largest of them and no more than their sum; an intersection no more than the
/// smallest. `None` when an input has no volume to bound it by.
pub(crate) fn allowed_volume(mode: csg::BoolMode, stock: f64, tools: &[f64]) -> Option<[f64; 2]> {
    if !(stock > 0.) || !tools.iter().all(|t| *t > 0.) || tools.is_empty() {
        return None;
    }
    let sum: f64 = tools.iter().sum();
    let largest = tools.iter().copied().fold(stock, f64::max);
    let smallest = tools.iter().copied().fold(stock, f64::min);
    let [low, high] = match mode {
        csg::BoolMode::Difference => [stock - sum, stock],
        csg::BoolMode::Union => [largest, stock + sum],
        csg::BoolMode::Intersection => [0., smallest],
    };
    // The boolean welds points closer than a micron or so; that moves a volume by far less
    // than this part in ten thousand of everything that went in.
    let slack = 1e-4 * (stock + sum);
    Some([low - slack, high + slack])
}

/// Fails a result of triangles whose volume is outside what its stock and tools allow: such a
/// body would be shown as "about" a volume that it is not. The engine asks with the noise of its
/// sums ([`check_volume_with_noise`]); this is the window alone.
#[cfg(test)]
pub(crate) fn check_volume(mode: csg::BoolMode, stock: f64, tools: &[f64], result: f64) -> Result<(), BuildError> {
    check_volume_with_noise(mode, stock, tools, result, 0.)
}

/// Like [`check_volume`], widening the allowed window by `noise` (the floating-point rounding
/// bound of the volume sums) so a body whose volume miss is within rounding noise is not refused
/// (Law A1 (c), N-602).
pub(crate) fn check_volume_with_noise(
    mode: csg::BoolMode,
    stock: f64,
    tools: &[f64],
    result: f64,
    noise: f64,
) -> Result<(), BuildError> {
    let Some([low, high]) = allowed_volume(mode, stock, tools) else { return Ok(()) };
    let pad = if noise.is_finite() && noise > 0. { noise } else { 0. };
    if (low - pad..=high + pad).contains(&result) {
        return Ok(());
    }
    let what = match mode {
        csg::BoolMode::Difference => "cut",
        csg::BoolMode::Union => "join",
        csg::BoolMode::Intersection => "intersection",
    };
    Err(BuildError::new(format!(
        "The approximate result of this {what} could not be trusted: it holds {} mm3, where this stock and tool allow {} to {} mm3",
        whole(result), whole(low.max(0.)), whole(high)
    )))
}

fn whole(volume: f64) -> String {
    let digits = format!("{:.0}", volume.abs());
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if volume < 0. { format!("-{out}") } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wrong_volume_of_two_touching_holes_is_outside_what_a_cut_allows() {
        let hole = 2. * std::f64::consts::PI * 25. * 6.;
        let error = check_volume(csg::BoolMode::Difference, 14_400., &[hole], 8_972.4787).unwrap_err();
        assert_eq!(error.message, "The approximate result of this cut could not be trusted: it holds 8,972 mm3, where this stock and tool allow 13,456 to 14,402 mm3");
        check_volume(csg::BoolMode::Difference, 14_400., &[hole], 13_458.718).unwrap();
    }

    #[test]
    fn each_mode_bounds_its_result_by_its_inputs() {
        let ok = |mode, result| check_volume(mode, 100., &[30., 20.], result).is_ok();
        for (mode, inside, outside) in [
            (csg::BoolMode::Difference, [50., 100.], [49.9, 100.1]),
            (csg::BoolMode::Union, [100., 150.], [99.9, 150.1]),
            (csg::BoolMode::Intersection, [0., 20.], [-0.1, 20.1]),
        ] {
            assert!(inside.iter().all(|&v| ok(mode, v)), "{mode:?}");
            assert!(outside.iter().all(|&v| !ok(mode, v)), "{mode:?}");
        }
        assert_eq!(allowed_volume(csg::BoolMode::Union, 100., &[-1.]), None);
        assert_eq!(allowed_volume(csg::BoolMode::Union, f64::NAN, &[1.]), None);
    }

    #[test]
    fn whatever_makepads_boolean_gives_for_one_tool_of_two_touching_shells_is_right_or_refused() {
        use makepad_csg_cad as cad;
        use std::f64::consts::{PI, TAU};
        let polygon = |cx: f64, start: f64| cad::Shape::Polygon {
            points: (0..72)
                .map(|k| {
                    let a = start + k as f64 * TAU / 72.;
                    [cx + 5. * a.cos(), if k == 0 { 0. } else { 5. * a.sin() }]
                })
                .map(|p| if p[0].abs() < 1e-12 { [0., p[1]] } else { p })
                .collect(),
            fillet: 0.,
        };
        // Both 72-gons have the corner (0, 0), where the circles touch: one tool of two shells.
        let regions = cad::Sketch::new(vec![polygon(-5., 0.), polygon(5., PI)]).regions(&crate::sketch::tolerance()).unwrap();
        let tool = cad::extrude(&regions, 10., 0., true).unwrap();
        let plate = makepad_csg_primitives::cube(makepad_csg_math::dvec3(60., 40., 6.), true);
        let result = cad::signed_volume(&cad::difference(&plate, &tool));
        let tool = cad::signed_volume(&tool);
        let right = (result - (14_400. - tool)).abs() < 1e-3 * 14_400.;
        assert!(right || check_volume(csg::BoolMode::Difference, 14_400., &[tool], result).is_err(), "{result} mm3 passed");
    }
}
