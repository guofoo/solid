//! The display approximation can reject its own construction. Only the exact
//! body's trims supply a dimension, and only a shortage is reported.
use crate::{BuildError, BuildErrorKind, FeatureRefusal, approximation::Approximation};

pub(crate) struct Width {
    pub face: String,
    pub both: bool,
    pub width: f64,
    pub need: f64,
    pub direction: &'static str,
    /// Whether the edge the face is beside was picked, or reached by running on.
    pub picked: bool,
    /// The lasting name of the edge the face is beside, where it has one.
    pub edge: Option<crate::PickName>,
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
        let edge = if w.picked { "this edge".to_owned() } else { format!("an edge this {tool} runs on to from the edge picked") };
        let beside = w.edge.map(|name| Box::new(crate::BesideEdge { name, said: format!(" beside {edge}."), picked: w.picked, tool }));
        return BuildError {
            message: format!(
                "{} is {} mm {} beside {edge}. {demand} {} mm.",
                w.face, have, w.direction, need
            ),
            beside,
            ..FeatureRefusal::FinishWidth.into()
        };
    }
    if let Some(reason) = reason {
        let sentence = kernel_sentence(reason);
        // The engineering status goes to the log, never to the person.
        if !sentence.as_deref().is_some_and(|why| reason.trim().trim_end_matches('.').ends_with(why)) {
            eprintln!("[solid-engine] {tool} refused by the exact kernel: {reason}");
        }
        let message = match sentence {
            Some(why) => format!("The exact kernel reports that {why}."),
            None => format!("The exact kernel could not make this {size} mm {tool}."),
        };
        return BuildError::refused(message.clone(), Approximation::FinishDetail(message.into()));
    }
    BuildError {
        kind: BuildErrorKind::MeshFinish,
        ..BuildError::new(format!("The triangle model could not verify the {size} mm {tool}."))
    }
}

/// What a person reads of the kernel facade's message about a fillet or chamfer: its
/// sentence, or None when nothing of it is a sentence. The facade appends the fillet
/// executive's engineering status as a trailing parenthesis ("(Fillet Corner Error:
/// Corner Edge Computation Failure)") and, where it has no words, passes the kernel's
/// status alone ("upstream status 1007"); those go to the log. The facade gives the two
/// joined in one string, so only a trailing parenthesis that names a kernel error is cut:
/// its own sentence's parentheses ("(a smaller size, or more material beside the
/// edge)", "(select that edge too)") are words and stay.
pub(crate) fn kernel_sentence(reason: &str) -> Option<String> {
    let mut why = reason.trim();
    for prefix in ["fillet: ", "chamfer: "] {
        why = why.strip_prefix(prefix).unwrap_or(why);
    }
    let mut why = why.trim_end_matches('.').trim_end();
    while let Some(open) = trailing_parenthesis(why) {
        if !engineering(&why[open + 1..why.len() - 1]) {
            break;
        }
        why = why[..open].trim_end();
    }
    (!why.is_empty() && !engineering(why)).then(|| why.to_owned())
}

/// Where the parenthesis that closes `s` opens, when `s` ends with one.
fn trailing_parenthesis(s: &str) -> Option<usize> {
    if !s.ends_with(')') {
        return None;
    }
    let mut depth = 0;
    for (i, c) in s.char_indices().rev() {
        match c {
            ')' => depth += 1,
            '(' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// Text from the kernel's engineering vocabulary, not a designer's: an executive error
/// ("Fillet Corner Error: ..."), a status number ("upstream status 1007", "NLib error"),
/// the kernel's error forms ("invalid input:", "degenerate geometry", "port invariant",
/// "unported", "did not converge", "gave up"), a path or a type name ("blend::p4",
/// "fillet_corner", "SolidError", "EdgeId").
pub(crate) fn engineering(text: &str) -> bool {
    const FORMS: [&str; 9] = [
        "Error:",
        "NLib error",
        "invalid input:",
        "degenerate geometry",
        "port invariant",
        "unported",
        "did not converge",
        "the kernel gave up",
        "geometry preparation required",
    ];
    let words: Vec<&str> = text.split_whitespace().collect();
    FORMS.iter().any(|f| text.contains(f))
        || words.windows(2).any(|w| {
            w[0].eq_ignore_ascii_case("status")
                && w[1].trim_matches(|c: char| !c.is_ascii_alphanumeric()).parse::<i64>().is_ok()
        })
        || words.iter().any(|w| {
            let w = w.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != ':');
            w.contains("::")
                || (w.contains('_') && w.chars().any(|c| c.is_ascii_alphabetic()))
                || w.as_bytes().windows(2).any(|p| p[0].is_ascii_lowercase() && p[1].is_ascii_uppercase())
        })
}

#[cfg(test)]
mod tests {
    //! Every kind of failure the facade can give a fillet or a chamfer (its sentences, from
    //! `vendor/csg_brep_model/src/ops.rs`), with each status the fillet executive can append
    //! (the kernel's error comments) and the kernel's bare statuses: the window shows the
    //! sentence whole, its own parentheses included, and never the status.
    use super::*;

    const SENTENCES: [&str; 9] = [
        "the 3 mm {what} does not fit: a face it runs onto is narrower than that (a smaller size, or more material beside the edge)",
        "the 3 mm {what} runs into a neighbouring face it cannot trim against (often too large for the material beside the edge: try a smaller size)",
        "the 3 mm {what} cannot be built along a selected edge",
        "the 3 mm {what} does not fit: a face beside the selected edges is 0.000597 mm wide, narrower than that (a smaller size, or more material beside the edge)",
        "the 3 mm {what} cannot end at (15.000, 0.000, 4.000), where the selected edge runs on smoothly into an edge that is not selected (select that edge too)",
        "the 3 mm {what} cannot close the corner at (0.000, 0.000, 4.000), where 2 of the selected edges meet",
        "the 3 mm {what} cannot end at (1.440, -17.942, 4.000), where the selected edge ends",
        "the 3 mm {what} cannot end the selected edge",
        "the 3 mm {what} cannot close a corner where the selected edges meet",
    ];
    /// The executive's comments (`vendor/csg_brep/src/blend`), none for a sentence alone.
    const NOTES: [&str; 16] = [
        "",
        "Fillet Corner Error: Corner Edge Computation Failure",
        "Fillet Corner Error: Corner End Face Creation Error",
        "Fillet Corner Error: Corner Face Creation Error",
        "Fillet Corner Error: Corner Geometry Computation Failure",
        "Fillet Corner Error: Edge Computation Failure After Rollover Adjustment",
        "Fillet Corner Error: Topology Adjustment Failure",
        "Fillet Corner Error: Unable to Compute Geometry",
        "Fillet Corner Error: Unable to Make Topology",
        "Fillet Corner Error: Vertex Computation Failure",
        "Fillet Solver Error: Rounds Of Two Edges Cross On A Face",
        "Fillet Solver Error: Unable to Process Rollover",
        "Fillet Error: a blend's rail runs inside the band another blend takes off a face they share (the blends are larger than the face allows)",
        "Fillet Error: a rail leaves the face it rolls on (the blend is larger than the faces allow)",
        "Fillet Error: a rail turns back on itself: the blend is wider than the face's curve allows (its rolling ball does not fit)",
        "Fillet Error: the blends take the whole of a face they roll on, some at an angle to it (the blend is larger than the faces allow)",
    ];
    /// The kernel's own error forms, with no words for a person (`SolidError`'s display).
    const BARE: [&str; 8] = [
        "upstream status 1007",
        "fillet_corner: upstream status 1001 at edge 12",
        "blend: NLib error NlNoConvergence (7)",
        "fillet: invalid input: radius",
        "corner: degenerate geometry at vertex 3",
        "fillet: port invariant: rail",
        "the kernel gave up: index out of range",
        "unported: upstream `BLD_corner` (unit blend.corner) is not ported yet",
    ];

    /// The brief's test, independent of `engineering`: "Error:", "status" and a number,
    /// or a kernel's type or path name.
    pub(crate) fn shows_a_status(s: &str) -> bool {
        let words: Vec<&str> = s.split_whitespace().collect();
        s.contains("Error:")
            || s.contains("::")
            || words.windows(2).any(|w| w[0] == "status" && w[1].chars().next().is_some_and(|c| c.is_ascii_digit()))
            || words.iter().any(|w| w.contains('_') || w.contains("NLib") || w.contains("Nl"))
    }

    #[test]
    fn a_refusal_shows_the_facades_sentence_and_never_the_kernels_status() {
        let mut wrong = Vec::new();
        let mut cells = 0;
        for round in [true, false] {
            let what = if round { "fillet" } else { "chamfer" };
            for sentence in SENTENCES {
                let sentence = sentence.replace("{what}", what);
                for note in NOTES {
                    cells += 1;
                    let reason = if note.is_empty() { format!("{what}: {sentence}") } else { format!("{what}: {sentence} ({note})") };
                    let shown = refusal(round, 3., None, Some(&reason)).message;
                    if shown != format!("The exact kernel reports that {sentence}.") || shows_a_status(&shown) {
                        wrong.push(format!("{reason:?} shows {shown:?}"));
                    }
                }
            }
            for bare in BARE {
                cells += 1;
                let shown = refusal(round, 3., None, Some(&format!("{what}: {bare}"))).message;
                if shown != format!("The exact kernel could not make this 3 mm {what}.") {
                    wrong.push(format!("{bare:?} shows {shown:?}"));
                }
            }
        }
        assert_eq!(cells, 2 * (9 * 16 + 8));
        assert!(wrong.is_empty(), "{} of {cells} cells:\n{}", wrong.len(), wrong.join("\n"));
    }
}
