//! The display approximation can reject its own construction. Only the exact
//! body's trims supply a dimension, and only a shortage is reported.
use crate::{BuildError, BuildErrorKind, FeatureRefusal, approximation::Approximation};

pub(crate) struct Width {
    pub face: String,
    pub both: bool,
    pub width: f64,
    pub need: f64,
    pub direction: &'static str,
}

fn mm(x: f64) -> String {
    let fixed = format!("{x:.6}");
    let short = fixed.trim_end_matches('0').trim_end_matches('.');
    if short == "0" && x != 0. {
        x.to_string()
    } else {
        short.to_owned()
    }
}

pub(crate) fn refusal(
    round: bool,
    size: f64,
    width: Option<Width>,
    reason: Option<&str>,
) -> BuildError {
    let tool = if round { "fillet" } else { "chamfer" };
    if let Some(w) = width {
        let (mut have, mut need) = (mm(w.width), mm(w.need));
        if have == need {
            have = w.width.to_string();
            need = w.need.to_string();
        }
        let demand = if w.both {
            format!("Two {size} mm {tool}s need")
        } else {
            format!("A {size} mm {tool} needs")
        };
        return BuildError {
            message: format!(
                "{} is {} mm {} beside this edge. {demand} {} mm.",
                w.face, have, w.direction, need
            ),
            ..FeatureRefusal::FinishWidth.into()
        };
    }
    if let Some(reason) = reason {
        let why = reason
            .strip_prefix("fillet: ")
            .or_else(|| reason.strip_prefix("chamfer: "))
            .unwrap_or(reason);
        let message = format!(
            "The exact kernel reports that {}.",
            why.trim_end_matches('.')
        );
        return BuildError::refused(message.clone(), Approximation::FinishDetail(message.into()));
    }
    BuildError {
        kind: BuildErrorKind::MeshFinish,
        ..BuildError::new(format!("The triangle model could not verify the {size} mm {tool}."))
    }
}
