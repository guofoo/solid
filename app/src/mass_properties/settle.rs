//! Laws 1–4 for Properties settles (propswrap1 round 2, propsrows1).
//!
//! Generated from the engine's own lists of approximation reasons (checked across whole production
//! files of `crates/engine/src/`, `crates/worker/src/`, and `vendor/csg_brep_model/src/`),
//! including `ShellDetail`, `DisplayWorker::on_exit` × `solid_worker::Exit`, `CHAMFER_AS_BEFORE`,
//! and `chain_words`, plus exact settle and refusals, against `measure` and `mass_note` shapes of
//! 1, 2 and 3+ rows (and shrinking transitions) at window widths 483, 1320 and 1600, plus
//! first-frame width rows and real documents through preview → settle.
use crate::*;
use makepad_widgets::ui_checks::UiCheckTarget;
use solid_engine::Engine;

const WINDOW_WIDTHS: [f64; 3] = [483., 1320., 1600.];

#[derive(Clone, Copy)]
struct SettleOutcome {
    /// Short identifier (for Approximation variants, the exact variant name; for Explained
    /// reasons, the literal substring from the source).
    key: &'static str,
    /// Exact text placed in `build_state` after settle.
    text: &'static str,
    /// Whether `rebuild` button is shown beside `build_state` (timed out / watchdog / stuck /
    /// worker failed).
    rebuild: bool,
    /// Whether `size_note_slot` and `mass_note_slot` hide (failed body without recovered mesh).
    failed: bool,
}

/// Every settle outcome the app can show in `build_state`: exact (clears), refusals (failed and
/// recovered), every variant of `crates/engine/src/approximation.rs::Approximation`, every
/// `explain(...)` / `unsupported(...)` / `Approximation::Explained(...)` reason in
/// `crates/engine/src/`, every `ShellDetail` reason in `vendor/csg_brep_model/src/`, every
/// `DisplayWorker::on_exit` × `solid_worker::Exit` text, `CHAMFER_AS_BEFORE`, and every composed
/// `chain_words` sentence in `crates/engine/src/mesh_engine.rs`.
const SETTLE_OUTCOMES: &[SettleOutcome] = &[
    // Exact settle (clears build_state).
    SettleOutcome {
        key: "Exact",
        text: "",
        rebuild: false,
        failed: false,
    },
    // Refusals (failed body: size_note_slot and mass_note_slot hidden; 158 px available -> 8 rows).
    SettleOutcome {
        key: "RefusalFailedShort",
        text: "The body could not be hollowed with 0.05 mm walls. Try a thinner wall.",
        rebuild: false,
        failed: true,
    },
    SettleOutcome {
        key: "RefusalFailedLong",
        text: "The face of Lower main structural mounting block with four counterbored clearance holes and secondary datum reference boss is 0.000597 mm wide beside an edge this fillet runs on to from the edge picked, Extrude 1 edge (Line 1 / Line 2). Two 50 mm fillets need 100 mm. Press Edit Sketch, click the lost curve, then press Release Reference to keep it as a sketch curve, Shift-click a new edge and press Replace Reference, or press Delete to remove it",
        rebuild: false,
        failed: true,
    },
    // Refusals on a recovered body (size_note_slot and mass_note_slot stay visible).
    SettleOutcome {
        key: "RefusalRecoveredShort",
        text: "The fillet is too large. Type a smaller radius",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "RefusalRecoveredLong",
        text: "The face of Extrude 1 is 0.000597 mm wide beside an edge this chamfer runs on to from the edge picked, Extrude 1 edge (Line 1 / Line 2). Two 100000000 mm chamfers need 200000000 mm. Type a smaller size",
        rebuild: false,
        failed: false,
    },
    // --- All 16 variants of enum Approximation (crates/engine/src/approximation.rs) ---
    SettleOutcome {
        key: "General",
        text: "approximate: the exact kernel could not verify this shape",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "CurvedRibContact",
        text: "approximate: a curved Rib contact requires a tessellated section",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "TriangleBudget",
        text: "approximate: the exact surface needs too many triangles",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "Triangles",
        text: "approximate: the exact surface failed its triangle check",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "Volume",
        text: "approximate: the exact volume could not be verified",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "Finish",
        text: "approximate: the exact finish could not be verified. Try a smaller size",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "FinishDetail",
        text: "approximate: The exact kernel reports that the 3 mm chamfer does not fit: a face beside the selected edges is 0.000597 mm wide, narrower than that (a smaller size, or more material beside the edge).",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "FinishDetailGeneric",
        text: "approximate: The exact kernel could not make this 3 mm fillet.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "FinishDetailNoRoom",
        text: "approximate: The exact kernel reports that the 3 mm fillet does not fit: a face it runs onto is narrower than that (a smaller size, or more material beside the edge).",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "FinishDetailTrim",
        text: "approximate: The exact kernel reports that the 3 mm fillet runs into a neighbouring face it cannot trim against (often too large for the material beside the edge: try a smaller size).",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "FinishDetailEdge",
        text: "approximate: The exact kernel reports that the 3 mm fillet cannot be built along a selected edge.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "FinishDetailCornerRunsOn",
        text: "approximate: The exact kernel reports that the 3 mm fillet cannot end at (10.000, 20.000, 30.000), where the selected edge runs on smoothly into an edge that is not selected (select that edge too).",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "FinishDetailCornerMeet",
        text: "approximate: The exact kernel reports that the 3 mm fillet cannot close the corner at (10.000, 20.000, 30.000), where 3 of the selected edges meet.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "FinishDetailCornerEnds",
        text: "approximate: The exact kernel reports that the 3 mm fillet cannot end at (10.000, 20.000, 30.000), where the selected edge ends.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "FinishDetailCornerSingle",
        text: "approximate: The exact kernel reports that the 3 mm fillet cannot end the selected edge.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "FinishDetailCornerUnknown",
        text: "approximate: The exact kernel reports that the 3 mm fillet cannot close a corner where the selected edges meet.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "FinishDetailChamferVarying",
        text: "approximate: The exact kernel reports that an exact chamfer needs an edge whose angle stays the same along its length.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "FinishDetailChamferCurved",
        text: "approximate: The exact kernel reports that an exact chamfer needs both faces to stay straight across the bevel.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "FinishDetailChamferRailSize",
        text: "approximate: The exact kernel reports that an exact chamfer could not keep the requested size along both faces.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "FinishDetailChamferUntargeted",
        text: "approximate: The exact kernel reports that an exact chamfer needs an edge between two measurable faces.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "FinishDetailEmpty",
        text: "approximate: The exact kernel reports that the result is empty.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "FinishDetailNotClosed",
        text: "approximate: The exact kernel reports that the result is not a closed solid.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "Shell",
        text: "approximate: the exact shell could not be verified. Try a thinner wall",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "TimedOut",
        text: "approximate: the exact build timed out",
        rebuild: true,
        failed: false,
    },
    SettleOutcome {
        key: "Watchdog",
        text: "approximate: the exact build stopped at its elapsed time limit. Choose Rebuild in the row's menu (right button) to try again",
        rebuild: true,
        failed: false,
    },
    SettleOutcome {
        key: "Stuck",
        text: "approximate: the exact build did not finish in two minutes of processor time. Suppress the last feature or make it simpler (fewer copies, a smaller fillet) to get an exact body",
        rebuild: true,
        failed: false,
    },
    SettleOutcome {
        key: "MeshOnly",
        text: "approximate: mesh-only mode is selected",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "Panicked",
        text: "approximate: an internal error stopped the exact build",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "WorkerStart",
        text: "approximate: the exact worker could not start",
        rebuild: true,
        failed: false,
    },
    // All four texts `Shared::on_exit` (`crates/engine/src/display_worker.rs`) × `solid_worker::Exit`
    // (`crates/worker/src/lib.rs`) can place in `Approximation::WorkerStopped`.
    SettleOutcome {
        key: "WorkerStopped",
        text: "approximate: The display refinement worker panicked",
        rebuild: true,
        failed: false,
    },
    SettleOutcome {
        key: "WorkerStoppedRefinementStopped",
        text: "approximate: The display refinement worker stopped",
        rebuild: true,
        failed: false,
    },
    SettleOutcome {
        key: "WorkerStoppedPreviewPanicked",
        text: "approximate: The display preview worker panicked",
        rebuild: true,
        failed: false,
    },
    SettleOutcome {
        key: "WorkerStoppedPreviewStopped",
        text: "approximate: The display preview worker stopped",
        rebuild: true,
        failed: false,
    },
    // --- All 9 DiagnosticKind::ShellDetail reasons (vendor/csg_brep_model/src/ops.rs & ops/shell_check.rs) ---
    SettleOutcome {
        key: "Explained",
        text: "approximate: a wall of 4 mm is thicker than the 3 mm round at [-19.1 -14.6 8.4] allows: its inside would turn inside out there",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ShellDetailJustOver",
        text: "approximate: a wall of 1.2 mm is just over the 1 mm round at [39.7 0.0 39.7]: a shell cannot be built that close to a round's radius; a wall of 1 mm or less, or 1.5 mm or more, can",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ShellDetailCrossed",
        text: "approximate: a wall of 15.6 mm is thicker than the part allows at [0.0 0.0 0.0]: its inside faces would cross there",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ShellDetailSolid",
        text: "approximate: a wall of 5 mm could not be made in this part: the kernel's shell stayed solid inside",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ShellDetailVerifyOffset",
        text: "approximate: the exact kernel could not verify a normal offset of 2 mm on every shell face",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ShellDetailOpeningNotFlat",
        text: "approximate: the selected shell opening is not a flat face",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ShellDetailUnproved",
        text: "approximate: the exact kernel could not verify a normal offset of 2 mm on every shell face (one is on its offset at its middle and not proven over the whole face)",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ShellDetailOpeningNotReached",
        text: "approximate: the inward offset does not reach the selected shell opening",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ShellDetailWallTooThin",
        text: "approximate: the shell wall measures 1.768 mm at [10.0 10.0 10.0], thinner than 2 mm",
        rebuild: false,
        failed: false,
    },
    // --- Chamfer chain: CHAMFER_AS_BEFORE and composed chain_words (crates/engine/src/mesh_engine.rs) ---
    SettleOutcome {
        key: "ChamferAsBefore",
        text: "approximate: The exact kernel cannot keep this Chamfer at its size along both faces, so it is built as before: set back by less than its size where its faces meet at more than a right angle, and by more where they meet at less.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ChamferChainAtSizeGeneral",
        text: "approximate: The exact body was not taken (the exact kernel could not verify this shape), so the Chamfer is cut at its size in triangles on the exact body before it.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ChamferChainAtSizeCurvedRibContact",
        text: "approximate: The exact body was not taken (a curved Rib contact requires a tessellated section), so the Chamfer is cut at its size in triangles on the exact body before it.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ChamferChainAtSizeTriangleBudget",
        text: "approximate: The exact body was not taken (the exact surface needs too many triangles), so the Chamfer is cut at its size in triangles on the exact body before it.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ChamferChainAtSizeTriangles",
        text: "approximate: The exact body was not taken (the exact surface failed its triangle check), so the Chamfer is cut at its size in triangles on the exact body before it.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ChamferChainAtSizeVolume",
        text: "approximate: The exact body was not taken (the exact volume could not be verified), so the Chamfer is cut at its size in triangles on the exact body before it.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ChamferChainAtSizeFinish",
        text: "approximate: The exact body was not taken (the exact finish could not be verified. Try a smaller size), so the Chamfer is cut at its size in triangles on the exact body before it.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ChamferChainAtSizeFinishDetail",
        text: "approximate: The exact body was not taken (The exact kernel reports that the 3 mm chamfer does not fit: a face beside the selected edges is 0.000597 mm wide, narrower than that (a smaller size, or more material beside the edge)), so the Chamfer is cut at its size in triangles on the exact body before it.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ChamferChainAtSizeShell",
        text: "approximate: The exact body was not taken (the exact shell could not be verified. Try a thinner wall), so the Chamfer is cut at its size in triangles on the exact body before it.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ChamferChainAtSizePanicked",
        text: "approximate: The exact body was not taken (an internal error stopped the exact build), so the Chamfer is cut at its size in triangles on the exact body before it.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ChamferChainAtSizeExplained",
        text: "approximate: The exact body was not taken (a wall of 1.2 mm is just over the 1 mm round at [39.7 0.0 39.7]: a shell cannot be built that close to a round's radius; a wall of 1 mm or less, or 1.5 mm or more, can), so the Chamfer is cut at its size in triangles on the exact body before it.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ChamferChainAsBeforeTriangleBudget",
        text: "approximate: The exact body was not taken (the exact surface needs too many triangles), so the Chamfer is built as before: set back by less than its size where its faces meet at more than a right angle, and by more where they meet at less.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ChamferChainAsBeforeTriangles",
        text: "approximate: The exact body was not taken (the exact surface failed its triangle check), so the Chamfer is built as before: set back by less than its size where its faces meet at more than a right angle, and by more where they meet at less.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ChamferChainAsBeforeVolume",
        text: "approximate: The exact body was not taken (the exact volume could not be verified), so the Chamfer is built as before: set back by less than its size where its faces meet at more than a right angle, and by more where they meet at less.",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "ChamferChainAsBeforeFinish",
        text: "approximate: The exact body was not taken (the exact finish could not be verified. Try a smaller size), so the Chamfer is built as before: set back by less than its size where its faces meet at more than a right angle, and by more where they meet at less.",
        rebuild: false,
        failed: false,
    },
    // --- Every explain(...) / unsupported(...) / Approximation::Explained(...) in crates/engine/src/ ---
    SettleOutcome {
        key: "the exact kernel could not offset the shell walls inward by",
        text: "approximate: the exact kernel could not offset the shell walls inward by 5 mm",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "the partial revolve did not preserve every face of the section",
        text: "approximate: the partial revolve did not preserve every face of the section",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "the partial revolve's volume disagrees with its section",
        text: "approximate: the partial revolve's volume disagrees with its section",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "a hole on a curved face needs a flat entry for an exact cut",
        text: "approximate: a hole on a curved face needs a flat entry for an exact cut",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "a placement scaled by",
        text: "approximate: a placement scaled by [1.0, 2.0, 1.0], which the exact kernel does not measure true",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "modelling steps",
        text: "approximate: more than 64 modelling steps",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "a sketch detail is smaller than the exact surface tolerance",
        text: "approximate: a sketch detail is smaller than the exact surface tolerance",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "tools",
        text: "approximate: more than 128 tools",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "inside a combination is built from triangles",
        text: "approximate: a ball inside a combination is built from triangles",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "outlines in the sketch",
        text: "approximate: more than 256 outlines in the sketch",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "an outline crosses itself",
        text: "approximate: an outline crosses itself",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "the sketch outlines touch or cross",
        text: "approximate: the sketch outlines touch or cross",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "tools in the sketch",
        text: "approximate: more than 128 tools in the sketch",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "this draft needs a circular sketch for an exact build",
        text: "approximate: this draft needs a circular sketch for an exact build",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "a dimension is outside the exact size range",
        text: "approximate: a dimension is outside the exact size range",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "this sweep needs a straight path for an exact build",
        text: "approximate: this sweep needs a straight path for an exact build",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "the exact sweep needs an open path and valid sketch planes",
        text: "approximate: the exact sweep needs an open path and valid sketch planes",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "revolving a circle uses triangles",
        text: "approximate: revolving a circle uses triangles",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "an exact revolve needs one outline",
        text: "approximate: an exact revolve needs one outline",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "the profile is too close to the axis for an exact partial revolve",
        text: "approximate: the profile is too close to the axis for an exact partial revolve",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "too many edges to finish at once. Pick fewer edges",
        text: "approximate: too many edges to finish at once. Pick fewer edges",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "the finish is too large for this rim. Try a smaller size",
        text: "approximate: the finish is too large for this rim. Try a smaller size",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "the shell opening has no unique face on its input",
        text: "approximate: the shell opening has no unique face on its input",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "more than 4096 hole entries",
        text: "approximate: more than 4096 hole entries",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "copies",
        text: "approximate: more than 128 copies",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "this feature on a ball uses triangles",
        text: "approximate: this feature on a ball uses triangles",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "this feature on a torus uses triangles",
        text: "approximate: this feature on a torus uses triangles",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "this feature on a pointed cone uses triangles",
        text: "approximate: this feature on a pointed cone uses triangles",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "more than 4096 feature copies",
        text: "approximate: more than 4096 feature copies",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "the path between sections is not perpendicular to the sketch",
        text: "approximate: the path between sections is not perpendicular to the sketch",
        rebuild: false,
        failed: false,
    },
    // Loft reasons (crates/engine/src/exact/recipe/loft.rs)
    SettleOutcome {
        key: "an exact loft needs two sections",
        text: "approximate: an exact loft needs two sections",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "an exact loft needs a gap from 0.05 to 100000 mm",
        text: "approximate: an exact loft needs a gap from 0.05 to 100000 mm",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "a loft between a round and a straight-sided section uses triangles",
        text: "approximate: a loft between a round and a straight-sided section uses triangles",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "an exact loft needs the sides of the rectangles to be parallel",
        text: "approximate: an exact loft needs the sides of the rectangles to be parallel",
        rebuild: false,
        failed: false,
    },
    SettleOutcome {
        key: "an exact loft needs identical outlines here, directly in line",
        text: "approximate: an exact loft needs identical outlines here, directly in line",
        rebuild: false,
        failed: false,
    },
];

/// Advance `i` past a Rust string literal (`"..."`), raw string literal (`r#"..."#`), or char
/// literal (`'x'`) starting at `i` in `bytes`. Returns `Some(new_i)` if a literal started there.
fn skip_rust_literal(bytes: &[u8], i: usize) -> Option<usize> {
    let n = bytes.len();
    if i >= n {
        return None;
    }
    if bytes[i] == b'"' {
        let mut j = i + 1;
        while j < n {
            if bytes[j] == b'\\' {
                j += 2;
                continue;
            }
            if bytes[j] == b'"' {
                return Some(j + 1);
            }
            j += 1;
        }
        return Some(n);
    }
    if bytes[i] == b'r'
        && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_'))
    {
        let mut h = 0usize;
        while i + 1 + h < n && bytes[i + 1 + h] == b'#' {
            h += 1;
        }
        if i + 1 + h < n && bytes[i + 1 + h] == b'"' {
            let mut j = i + 2 + h;
            while j < n {
                if bytes[j] == b'"'
                    && j + h < n
                    && (0..h).all(|k| bytes[j + 1 + k] == b'#')
                {
                    return Some(j + 1 + h);
                }
                j += 1;
            }
            return Some(n);
        }
    }
    if bytes[i] == b'\'' {
        if i + 1 < n && bytes[i + 1] == b'\\' {
            let mut j = i + 3;
            while j < n && j < i + 12 {
                if bytes[j] == b'\'' {
                    return Some(j + 1);
                }
                j += 1;
            }
        } else if i + 2 < n && bytes[i + 2] == b'\'' {
            return Some(i + 3);
        }
    }
    None
}

/// Remove only `#[cfg(test)]`-attributed items, fields, statements and blocks from `raw` while
/// keeping all non-test production code across the entire file and preserving line numbers
/// (review DL O2 / propsrows1 item 2).
fn strip_cfg_test_items(raw: &str) -> String {
    let no_comments = crate::tests::sources::without_comments(raw);
    let mut bytes = no_comments.into_bytes();
    let n = bytes.len();
    let mut i = 0usize;
    while i < n {
        if let Some(next) = skip_rust_literal(&bytes, i) {
            i = next;
            continue;
        }
        if bytes[i] == b'#' && i + 1 < n && bytes[i + 1] == b'[' {
            // Check whether this outer attribute is `#[cfg(test)]`.
            let attr_start = i;
            let mut j = i + 2;
            let mut bracket_depth = 1i32;
            while j < n && bracket_depth > 0 {
                if let Some(next) = skip_rust_literal(&bytes, j) {
                    j = next;
                    continue;
                }
                match bytes[j] {
                    b'[' => bracket_depth += 1,
                    b']' => bracket_depth -= 1,
                    _ => {}
                }
                j += 1;
            }
            let attr_text: String = bytes[attr_start..j]
                .iter()
                .filter(|b| !b.is_ascii_whitespace())
                .map(|&b| b as char)
                .collect();
            if attr_text != "#[cfg(test)]" {
                i = j;
                continue;
            }
            // Skip any following whitespace and chained outer attributes `#[...]`.
            let mut k = j;
            loop {
                while k < n && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k + 1 < n && bytes[k] == b'#' && bytes[k + 1] == b'[' {
                    k += 2;
                    let mut bd = 1i32;
                    while k < n && bd > 0 {
                        if let Some(next) = skip_rust_literal(&bytes, k) {
                            k = next;
                            continue;
                        }
                        match bytes[k] {
                            b'[' => bd += 1,
                            b']' => bd -= 1,
                            _ => {}
                        }
                        k += 1;
                    }
                } else {
                    break;
                }
            }
            // Advance past visibility / modifiers to classify the attributed item.
            let mut head = k;
            loop {
                while head < n && bytes[head].is_ascii_whitespace() {
                    head += 1;
                }
                let word_start = head;
                while head < n && (bytes[head].is_ascii_alphanumeric() || bytes[head] == b'_') {
                    head += 1;
                }
                let word = &bytes[word_start..head];
                if word == b"pub" {
                    let mut p = head;
                    while p < n && bytes[p].is_ascii_whitespace() {
                        p += 1;
                    }
                    if p < n && bytes[p] == b'(' {
                        let mut pd = 1i32;
                        p += 1;
                        while p < n && pd > 0 {
                            match bytes[p] {
                                b'(' => pd += 1,
                                b')' => pd -= 1,
                                _ => {}
                            }
                            p += 1;
                        }
                        head = p;
                    }
                    continue;
                }
                if matches!(word, b"unsafe" | b"async" | b"default") {
                    continue;
                }
                if word == b"const" {
                    let mut p = head;
                    while p < n && bytes[p].is_ascii_whitespace() {
                        p += 1;
                    }
                    if bytes[p..].starts_with(b"fn")
                        && p + 2 < n
                        && !(bytes[p + 2].is_ascii_alphanumeric() || bytes[p + 2] == b'_')
                    {
                        continue;
                    }
                }
                let end = if matches!(
                    word,
                    b"mod" | b"fn" | b"struct" | b"enum" | b"trait" | b"impl" | b"union"
                ) {
                    scan_braced_or_semi(&bytes, head)
                } else if matches!(word, b"let" | b"const" | b"static" | b"type" | b"use") {
                    scan_until_semi(&bytes, head)
                } else if word == b"if" {
                    scan_if_chain(&bytes, head)
                } else if word.is_empty() && k < n && bytes[k] == b'{' {
                    scan_matching_delim(&bytes, k, b'{', b'}')
                } else {
                    scan_field_or_stmt(&bytes, k)
                };
                for b in &mut bytes[attr_start..end] {
                    if *b != b'\n' {
                        *b = b' ';
                    }
                }
                i = end;
                break;
            }
            continue;
        }
        i += 1;
    }
    String::from_utf8(bytes).unwrap()
}

fn scan_matching_delim(bytes: &[u8], open_at: usize, open: u8, close: u8) -> usize {
    let n = bytes.len();
    let mut i = open_at + 1;
    let mut depth = 1i32;
    while i < n && depth > 0 {
        if let Some(next) = skip_rust_literal(bytes, i) {
            i = next;
            continue;
        }
        if bytes[i] == open {
            depth += 1;
        } else if bytes[i] == close {
            depth -= 1;
        }
        i += 1;
    }
    i
}

fn scan_braced_or_semi(bytes: &[u8], start: usize) -> usize {
    let n = bytes.len();
    let mut i = start;
    let mut depth = 0i32;
    while i < n {
        if let Some(next) = skip_rust_literal(bytes, i) {
            i = next;
            continue;
        }
        match bytes[i] {
            b'(' | b'[' => depth += 1,
            b')' | b']' => depth = (depth - 1).max(0),
            b';' if depth == 0 => return i + 1,
            b'{' if depth == 0 => return scan_matching_delim(bytes, i, b'{', b'}'),
            _ => {}
        }
        i += 1;
    }
    n
}

fn scan_until_semi(bytes: &[u8], start: usize) -> usize {
    let n = bytes.len();
    let mut i = start;
    let mut depth = 0i32;
    while i < n {
        if let Some(next) = skip_rust_literal(bytes, i) {
            i = next;
            continue;
        }
        match bytes[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                if depth == 0 {
                    return i;
                }
                depth -= 1;
            }
            b';' if depth == 0 => return i + 1,
            _ => {}
        }
        i += 1;
    }
    n
}

fn scan_if_chain(bytes: &[u8], start: usize) -> usize {
    let n = bytes.len();
    let mut i = scan_braced_or_semi(bytes, start);
    loop {
        let mut p = i;
        while p < n && bytes[p].is_ascii_whitespace() {
            p += 1;
        }
        if bytes[p..].starts_with(b"else")
            && (p + 4 == n || !(bytes[p + 4].is_ascii_alphanumeric() || bytes[p + 4] == b'_'))
        {
            i = scan_braced_or_semi(bytes, p + 4);
        } else {
            return i;
        }
    }
}

fn scan_field_or_stmt(bytes: &[u8], start: usize) -> usize {
    let n = bytes.len();
    let mut i = start;
    let mut depth = 0i32;
    while i < n {
        if let Some(next) = skip_rust_literal(bytes, i) {
            i = next;
            continue;
        }
        match bytes[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                if depth == 0 {
                    return i;
                }
                depth -= 1;
            }
            b';' | b',' if depth == 0 => return i + 1,
            _ => {}
        }
        i += 1;
    }
    n
}

/// Extract decoded Rust string literals (handling `\` line continuations and standard escapes)
/// together with their 1-based line number inside `src`.
fn string_literals_with_lines(src: &str, base_line: usize) -> Vec<(usize, String)> {
    let bytes = src.as_bytes();
    let n = bytes.len();
    let mut out = Vec::new();
    let mut i = 0usize;
    let mut line = base_line;
    while i < n {
        if bytes[i] == b'\n' {
            line += 1;
            i += 1;
            continue;
        }
        if bytes[i] == b'\'' {
            if let Some(next) = skip_rust_literal(bytes, i) {
                line += bytes[i..next].iter().filter(|&&b| b == b'\n').count();
                i = next;
                continue;
            }
        }
        if bytes[i] == b'r'
            && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_'))
        {
            let mut h = 0usize;
            while i + 1 + h < n && bytes[i + 1 + h] == b'#' {
                h += 1;
            }
            if i + 1 + h < n && bytes[i + 1 + h] == b'"' {
                let start_line = line;
                let mut j = i + 2 + h;
                let content_start = j;
                while j < n {
                    if bytes[j] == b'\n' {
                        line += 1;
                    }
                    if bytes[j] == b'"'
                        && j + h < n
                        && (0..h).all(|k| bytes[j + 1 + k] == b'#')
                    {
                        out.push((start_line, src[content_start..j].to_string()));
                        i = j + 1 + h;
                        break;
                    }
                    j += 1;
                }
                if j >= n {
                    break;
                }
                continue;
            }
        }
        if bytes[i] == b'"' {
            let start_line = line;
            let mut s = String::new();
            let mut j = i + 1;
            while j < n {
                let c = src[j..].chars().next().unwrap();
                if c == '"' {
                    j += 1;
                    break;
                }
                if c == '\\' {
                    j += 1;
                    if j >= n {
                        break;
                    }
                    let esc = src[j..].chars().next().unwrap();
                    if esc == '\n' {
                        line += 1;
                        j += 1;
                        while j < n && matches!(bytes[j], b' ' | b'\t') {
                            j += 1;
                        }
                    } else if esc == '\r' && j + 1 < n && bytes[j + 1] == b'\n' {
                        line += 1;
                        j += 2;
                        while j < n && matches!(bytes[j], b' ' | b'\t') {
                            j += 1;
                        }
                    } else {
                        match esc {
                            'n' => s.push('\n'),
                            'r' => s.push('\r'),
                            't' => s.push('\t'),
                            '\\' => s.push('\\'),
                            '"' => s.push('"'),
                            '\'' => s.push('\''),
                            other => s.push(other),
                        }
                        j += esc.len_utf8();
                    }
                } else {
                    if c == '\n' {
                        line += 1;
                    }
                    s.push(c);
                    j += c.len_utf8();
                }
            }
            out.push((start_line, s));
            i = j;
            continue;
        }
        i += 1;
    }
    out
}

/// Extract balanced `(...)` call arguments for every occurrence of `needle` (ending with `(`)
/// in `src`, returning `(byte_offset, 1-based line, args_slice)`.
fn call_args_with_lines_and_pos<'a>(src: &'a str, needle: &str) -> Vec<(usize, usize, &'a str)> {
    let bytes = src.as_bytes();
    let n = bytes.len();
    let mut out = Vec::new();
    let mut i = 0usize;
    let mut line = 1usize;
    while i < n {
        if let Some(next) = skip_rust_literal(bytes, i) {
            line += bytes[i..next].iter().filter(|&&b| b == b'\n').count();
            i = next;
            continue;
        }
        if src[i..].starts_with(needle) {
            let prev_ok = needle.starts_with('.')
                || i == 0
                || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
            if prev_ok {
                let arg_start = i + needle.len();
                let mut depth = 1i32;
                let mut j = arg_start;
                while j < n && depth > 0 {
                    if let Some(next) = skip_rust_literal(bytes, j) {
                        j = next;
                        continue;
                    }
                    match bytes[j] {
                        b'(' => depth += 1,
                        b')' => depth -= 1,
                        _ => {}
                    }
                    j += 1;
                }
                let arg_end = if depth == 0 { j - 1 } else { n };
                out.push((i, line, &src[arg_start..arg_end]));
                line += bytes[i..arg_start].iter().filter(|&&b| b == b'\n').count();
                i = arg_start;
                continue;
            }
        }
        if bytes[i] == b'\n' {
            line += 1;
        }
        i += 1;
    }
    out
}

fn call_args_with_lines<'a>(src: &'a str, needle: &str) -> Vec<(usize, &'a str)> {
    call_args_with_lines_and_pos(src, needle)
        .into_iter()
        .map(|(_, line, args)| (line, args))
        .collect()
}

/// Extract string literals that represent reason text from an expression: inside `format!(...)`
/// take only the format template (first literal), while outside `format!(...)` take every
/// string literal (e.g. arms of a `match` or `if`/`else`).
fn extract_reason_literals(expr: &str, base_line: usize) -> Vec<(usize, String)> {
    let bytes = expr.as_bytes();
    let n = bytes.len();
    let mut out = Vec::new();
    let mut i = 0usize;
    let mut line = base_line;
    while i < n {
        if expr[i..].starts_with("format!(")
            && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_'))
        {
            let arg_start = i + "format!(".len();
            let mut depth = 1i32;
            let mut j = arg_start;
            while j < n && depth > 0 {
                if let Some(next) = skip_rust_literal(bytes, j) {
                    j = next;
                    continue;
                }
                match bytes[j] {
                    b'(' => depth += 1,
                    b')' => depth -= 1,
                    _ => {}
                }
                j += 1;
            }
            let arg_end = if depth == 0 { j - 1 } else { n };
            let fmt_line = line + bytes[i..arg_start].iter().filter(|&&b| b == b'\n').count();
            if let Some((lit_line, lit)) =
                string_literals_with_lines(&expr[arg_start..arg_end], fmt_line)
                    .into_iter()
                    .next()
            {
                out.push((lit_line, lit));
            }
            line += bytes[i..j].iter().filter(|&&b| b == b'\n').count();
            i = j;
            continue;
        }
        if bytes[i] == b'"'
            || (bytes[i] == b'r'
                && i + 1 < n
                && (bytes[i + 1] == b'"' || bytes[i + 1] == b'#'))
        {
            if let Some(next) = skip_rust_literal(bytes, i) {
                let lits = string_literals_with_lines(&expr[i..next], line);
                out.extend(lits);
                line += bytes[i..next].iter().filter(|&&b| b == b'\n').count();
                i = next;
                continue;
            }
        }
        if let Some(next) = skip_rust_literal(bytes, i) {
            line += bytes[i..next].iter().filter(|&&b| b == b'\n').count();
            i = next;
            continue;
        }
        if bytes[i] == b'\n' {
            line += 1;
        }
        i += 1;
    }
    out
}

/// Resolve a reason constructed in a local `let [mut] ident = ...;` binding (or file `const`)
/// before `call_offset` inside the enclosing function (settleguard2 item 3b).
fn resolve_binding_literals(prod: &str, call_offset: usize, ident: &str) -> Vec<(usize, String)> {
    let before = &prod[..call_offset];
    if ident.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_') {
        let needle = format!("const {ident}");
        if let Some(at) = prod.find(&needle) {
            let after_name = &prod[at + needle.len()..];
            if after_name.starts_with(':') || after_name.starts_with(' ') {
                if let Some(eq_rel) = after_name.find('=') {
                    let rhs_start = at + needle.len() + eq_rel + 1;
                    let end = scan_until_semi(prod.as_bytes(), rhs_start);
                    let rhs_line = 1 + prod[..rhs_start].bytes().filter(|&b| b == b'\n').count();
                    return extract_reason_literals(&prod[rhs_start..end], rhs_line);
                }
            }
        }
        return Vec::new();
    }
    // Bound the search to the enclosing `fn ` body.
    let mut fn_start = 0usize;
    let mut scan = 0usize;
    while let Some(rel) = before[scan..].find("fn ") {
        let at = scan + rel;
        let prev_ok = at == 0
            || !(before.as_bytes()[at - 1].is_ascii_alphanumeric()
                || before.as_bytes()[at - 1] == b'_');
        if prev_ok {
            fn_start = at;
        }
        scan = at + 3;
    }
    let scope = &before[fn_start..];
    // Find the last `let [mut] <ident>` binding before the call.
    let mut best_rhs: Option<usize> = None;
    for prefix in [format!("let {ident}"), format!("let mut {ident}")] {
        let mut cur = 0usize;
        while let Some(rel) = scope[cur..].find(&prefix) {
            let at = cur + rel;
            let prev_ok = at == 0
                || !(scope.as_bytes()[at - 1].is_ascii_alphanumeric()
                    || scope.as_bytes()[at - 1] == b'_');
            let after_at = at + prefix.len();
            let next_ok = scope.as_bytes().get(after_at).is_some_and(|&b| {
                matches!(b, b' ' | b'\t' | b'\n' | b'\r' | b':' | b'=')
            });
            if prev_ok && next_ok {
                let tail = &scope[after_at..];
                if let Some(eq_rel) = tail.find('=') {
                    // Reject `==` comparisons or `let` statements past a `;`.
                    let between = &tail[..eq_rel];
                    let is_eq_eq = tail.as_bytes().get(eq_rel + 1) == Some(&b'=');
                    if !between.contains(';') && !is_eq_eq {
                        let abs_rhs = fn_start + after_at + eq_rel + 1;
                        best_rhs = Some(best_rhs.map_or(abs_rhs, |prev| prev.max(abs_rhs)));
                    }
                }
            }
            cur = after_at;
        }
    }
    let Some(rhs_start) = best_rhs else {
        return Vec::new();
    };
    let end = scan_until_semi(prod.as_bytes(), rhs_start);
    let rhs_line = 1 + prod[..rhs_start].bytes().filter(|&b| b == b'\n').count();
    extract_reason_literals(&prod[rhs_start..end], rhs_line)
}

/// Find the body `{ ... }` of a named Rust function `fn <name>` in `src`, returning
/// `(1-based start line of body, body_str)`.
fn fn_body_with_line<'a>(src: &'a str, fn_name: &str) -> Option<(usize, &'a str)> {
    let needle = format!("fn {fn_name}");
    let mut scan = 0usize;
    while let Some(rel) = src[scan..].find(&needle) {
        let at = scan + rel;
        let after = src.as_bytes().get(at + needle.len()).copied();
        let prev_ok = at == 0
            || !(src.as_bytes()[at - 1].is_ascii_alphanumeric()
                || src.as_bytes()[at - 1] == b'_');
        if prev_ok && matches!(after, Some(b'(' | b'<')) {
            let open_rel = src[at..].find('{')?;
            let open = at + open_rel;
            let end = scan_matching_delim(src.as_bytes(), open, b'{', b'}');
            let start_line = 1 + src[..open].bytes().filter(|&b| b == b'\n').count();
            return Some((start_line, &src[open..end]));
        }
        scan = at + needle.len();
    }
    None
}

/// Split a Rust format/literal string around `{...}` placeholders, returning every non-empty
/// trimmed static text piece (including short words; settleguard2 item 3d).
fn static_format_pieces(literal: &str) -> Vec<&str> {
    let mut pieces = Vec::new();
    let mut rest = literal;
    while let Some(open) = rest.find('{') {
        let before = rest[..open].trim();
        if !before.is_empty() {
            pieces.push(before);
        }
        if rest[open..].starts_with("{{") {
            rest = &rest[open + 2..];
            continue;
        }
        if let Some(close) = rest[open..].find('}') {
            rest = &rest[open + close + 1..];
        } else {
            rest = "";
            break;
        }
    }
    let tail = rest.trim();
    if !tail.is_empty() {
        pieces.push(tail);
    }
    pieces
}

fn text_matches_pieces_in_order(haystack: &str, pieces: &[&str]) -> bool {
    let mut rest = haystack;
    for &piece in pieces {
        let Some(pos) = rest.find(piece) else {
            return false;
        };
        rest = &rest[pos + piece.len()..];
    }
    true
}

/// Check that every static text piece of `literal` (after splitting around `{...}`, keeping short
/// words) appears in order inside a single row of `SETTLE_OUTCOMES` (settleguard2 item 3d).
fn literal_covered_by_table(literal: &str) -> bool {
    let pieces = static_format_pieces(literal);
    if pieces.is_empty()
        || !pieces
            .iter()
            .any(|p| p.chars().any(|c| c.is_ascii_alphabetic()))
    {
        return true;
    }
    SETTLE_OUTCOMES
        .iter()
        .any(|o| text_matches_pieces_in_order(o.text, &pieces))
}

fn literal_covered_with_affixes(literal: &str, prefix: &str, suffix: &str) -> bool {
    let pieces = static_format_pieces(literal);
    if pieces.is_empty()
        || !pieces
            .iter()
            .any(|p| p.chars().any(|c| c.is_ascii_alphabetic()))
    {
        return true;
    }
    SETTLE_OUTCOMES.iter().any(|o| {
        let Some(mid) = o.text.strip_prefix(prefix).and_then(|s| s.strip_suffix(suffix)) else {
            return false;
        };
        text_matches_pieces_in_order(mid, &pieces)
    })
}

/// Guard:
/// 1. Every variant of `Approximation` (`crates/engine/src/approximation.rs`).
/// 2. Every `explain(...)`, `unsupported(...)`, `Approximation::Explained(...)` literal across
///    the whole production code of `crates/engine/src/` (past early `#[cfg(test)]` markers).
/// 3. Every `ShellDetail` reason in `vendor/csg_brep_model/src/` (`ops.rs` and `ops/shell_check.rs`).
/// 4. `CHAMFER_AS_BEFORE` and every composed `chain_words` sentence in `crates/engine/src/mesh_engine.rs`
///    for every link and every reason the chain takes.
/// 5. Every composed `Shared::on_exit` (`crates/engine/src/display_worker.rs`) × `solid_worker::Exit`
///    (`crates/worker/src/lib.rs`) sentence.
#[test]
fn every_engine_approximation_reason_is_in_the_settle_table() {
    let root = crate::tests::sources::root();
    let mut missing = Vec::new();

    // --- 1. enum Approximation variants and their fixed reason() strings ---
    let approx_raw =
        std::fs::read_to_string(root.join("crates/engine/src/approximation.rs")).unwrap();
    let approx_prod = strip_cfg_test_items(&approx_raw);
    let mut approx_consts: std::collections::HashMap<String, (usize, String)> =
        std::collections::HashMap::new();
    // Parse `const NAME: &str = "...";` in approximation.rs (e.g. TIMEOUT, STUCK, FORCED).
    let mut cscan = 0usize;
    while let Some(rel) = approx_prod[cscan..].find("const ") {
        let at = cscan + rel;
        let part = &approx_prod[at + "const ".len()..];
        let cname = part
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .next()
            .unwrap_or("");
        if let Some(semi) = part.find(';') {
            let c_line = 1 + approx_prod[..at].bytes().filter(|&b| b == b'\n').count();
            let lits = string_literals_with_lines(&part[..semi], c_line);
            if let Some((lit_line, val)) = lits.into_iter().next() {
                approx_consts.insert(cname.to_string(), (lit_line, val));
            }
        }
        cscan = at + "const ".len();
    }

    let enum_start = approx_prod
        .find("enum Approximation {")
        .expect("enum Approximation");
    let enum_open = enum_start + approx_prod[enum_start..].find('{').unwrap();
    let enum_end = scan_matching_delim(approx_prod.as_bytes(), enum_open, b'{', b'}');
    let enum_body = &approx_prod[enum_open + 1..enum_end - 1];
    let mut all_variants: Vec<String> = Vec::new();
    let mut payload_variants: std::collections::HashSet<String> = std::collections::HashSet::new();
    for line in enum_body.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let variant = trimmed
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .next()
            .unwrap_or("");
        if variant.is_empty() {
            continue;
        }
        if trimmed.contains('(') {
            payload_variants.insert(variant.to_string());
        }
        all_variants.push(variant.to_string());
        if !SETTLE_OUTCOMES.iter().any(|o| o.key == variant) {
            missing.push(format!("Approximation::{variant}"));
        }
    }

    // Parse fixed reason strings from `fn reason(&self)` in approximation.rs, and verify that
    // every fixed variant's words in SETTLE_OUTCOMES match the engine verbatim (settleguard2 3a).
    let mut fixed_reasons: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();
    let (reason_start_line, reason_body) =
        fn_body_with_line(&approx_prod, "reason").expect("Approximation::reason");
    for (idx, line) in reason_body.lines().enumerate() {
        let arm_line = reason_start_line + idx;
        let trimmed = line.trim();
        let Some(after_self) = trimmed.strip_prefix("Self::") else {
            continue;
        };
        let Some((lhs, rhs)) = after_self.split_once("=>") else {
            continue;
        };
        if lhs.contains('|') || lhs.contains('(') {
            continue;
        }
        let vname = lhs.trim();
        let rhs_trim = rhs.trim().trim_end_matches(',');
        let resolved = if let Some((_, lit)) =
            string_literals_with_lines(rhs_trim, arm_line).into_iter().next()
        {
            Some((arm_line, lit))
        } else {
            approx_consts.get(rhs_trim).cloned()
        };
        if let Some((src_line, reason_str)) = resolved {
            let expected = format!("approximate: {reason_str}");
            if !SETTLE_OUTCOMES
                .iter()
                .any(|o| o.key == vname && o.text == expected)
            {
                missing.push(format!(
                    "crates/engine/src/approximation.rs:{src_line}: Approximation::{vname} text differs from SETTLE_OUTCOMES (engine says {expected:?})"
                ));
            }
            fixed_reasons.insert(vname.to_string(), reason_str);
        }
    }
    for vname in &all_variants {
        if !payload_variants.contains(vname) && !fixed_reasons.contains_key(vname) {
            missing.push(format!(
                "crates/engine/src/approximation.rs: fixed variant Approximation::{vname} has no parsed reason() arm"
            ));
        }
    }

    // Parse `given_up` variants from `fn given_up(&self)`.
    let (_, given_up_body) =
        fn_body_with_line(&approx_prod, "given_up").expect("Approximation::given_up");
    let mut given_up_variants: std::collections::HashSet<String> = std::collections::HashSet::new();
    for part in given_up_body.split("Self::").skip(1) {
        let vname = part
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .next()
            .unwrap_or("");
        if !vname.is_empty() {
            given_up_variants.insert(vname.to_string());
        }
    }

    // --- 2. Whole-file production scan of crates/engine/src/ (3c, 3b, 3d) ---
    let engine_src = root.join("crates/engine/src");
    let engine_files: Vec<std::path::PathBuf> = crate::tests::sources::rust_files()
        .into_iter()
        .filter(|p| p.starts_with(&engine_src))
        .collect();
    let test_only_engine = crate::tests::sources::test_only_modules(&engine_files);
    for path in &engine_files {
        if test_only_engine.contains(path) {
            continue;
        }
        let raw = std::fs::read_to_string(path).unwrap();
        let prod = strip_cfg_test_items(&raw);
        let rel = path.strip_prefix(root).unwrap().to_string_lossy();
        for needle in [
            "explain(",
            "unsupported(",
            "Approximation::Explained(",
            "Approximation::FinishDetail(",
            "Approximation::WorkerStopped(",
        ] {
            for (call_offset, call_line, args) in call_args_with_lines_and_pos(&prod, needle) {
                let direct = extract_reason_literals(args, call_line);
                if !direct.is_empty() {
                    for (lit_line, literal) in direct {
                        if !literal_covered_by_table(&literal) {
                            missing.push(format!("{rel}:{lit_line}: {needle}{literal:?})"));
                        }
                    }
                } else {
                    // Item 3b: reason built in a local binding (or const) and wrapped afterwards.
                    let trimmed = args
                        .trim()
                        .trim_start_matches('&')
                        .trim_start_matches("mut ")
                        .trim();
                    let ident = trimmed
                        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                        .next()
                        .unwrap_or("");
                    if !ident.is_empty()
                        && !matches!(ident, "CHAMFER_AS_BEFORE" | "chain_words")
                    {
                        for (lit_line, literal) in
                            resolve_binding_literals(&prod, call_offset, ident)
                        {
                            if !literal_covered_by_table(&literal) {
                                missing.push(format!(
                                    "{rel}:{lit_line}: {needle}{ident}) -> {literal:?}"
                                ));
                            }
                        }
                    }
                }
            }
        }
    }

    // --- 3. ShellDetail & FinishDetail facade sentences in vendor/csg_brep_model/src/ (3c) ---
    let mut vendor_files = Vec::new();
    fn walk_rs(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let p = entry.path();
            if p.is_dir() {
                walk_rs(&p, out);
            } else if p.extension().is_some_and(|e| e == "rs") {
                out.push(p);
            }
        }
    }
    walk_rs(&root.join("vendor/csg_brep_model/src"), &mut vendor_files);
    vendor_files.sort();
    let mut shell_detail_count = 0usize;
    let mut finish_facade_count = 0usize;
    for path in &vendor_files {
        let raw = std::fs::read_to_string(path).unwrap();
        let prod = strip_cfg_test_items(&raw);
        let rel = path.strip_prefix(root).unwrap().to_string_lossy();
        // Direct `DiagnosticKind::ShellDetail(...)` and `detail(...)` in any file constructing ShellDetail.
        if prod.contains("ShellDetail(") {
            let mut checked_closures: std::collections::HashSet<String> =
                std::collections::HashSet::new();
            for needle in ["ShellDetail(", "detail("] {
                for (call_line, args) in call_args_with_lines(&prod, needle) {
                    let lits = extract_reason_literals(args, call_line);
                    if !lits.is_empty() {
                        for (lit_line, literal) in lits {
                            shell_detail_count += 1;
                            if !literal_covered_by_table(&literal) {
                                missing.push(format!(
                                    "{rel}:{lit_line}: ShellDetail {literal:?}"
                                ));
                            }
                        }
                    } else {
                        // Local helper closure called inside `detail(helper(...))` (e.g. `just_over_words`).
                        let callee = args
                            .trim()
                            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                            .next()
                            .unwrap_or("");
                        if !callee.is_empty()
                            && !matches!(callee, "format" | "words" | "reason" | "String")
                            && checked_closures.insert(callee.to_string())
                        {
                            let binding = format!("let {callee} =");
                            if let Some(at) = prod.find(&binding) {
                                let end = scan_until_semi(&prod.as_bytes(), at);
                                let bind_line =
                                    1 + prod[..at].bytes().filter(|&b| b == b'\n').count();
                                for (lit_line, literal) in
                                    extract_reason_literals(&prod[at..end], bind_line)
                                {
                                    shell_detail_count += 1;
                                    if !literal_covered_by_table(&literal) {
                                        missing.push(format!(
                                            "{rel}:{lit_line}: ShellDetail ({callee}) {literal:?}"
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        // `ops/shell_check.rs::verify` returns `Ok(Some(reason))` wrapped in `ShellDetail` by `ops.rs`.
        if rel.ends_with("ops/shell_check.rs") {
            for (call_line, args) in call_args_with_lines(&prod, "Some(") {
                for (lit_line, literal) in extract_reason_literals(args, call_line) {
                    shell_detail_count += 1;
                    if !literal_covered_by_table(&literal) {
                        missing.push(format!("{rel}:{lit_line}: shell_check {literal:?}"));
                    }
                }
            }
        }
        // Facade Fillet & Chamfer sentences reaching `Approximation::FinishDetail` (settleguard2 3c).
        if rel.ends_with("vendor/csg_brep_model/src/ops.rs") {
            const PREFIX: &str = "approximate: The exact kernel reports that ";
            const SUFFIX: &str = ".";
            for fn_name in ["blend_failure", "corner_failure"] {
                let (fn_line, fn_body) =
                    fn_body_with_line(&prod, fn_name).unwrap_or_else(|| panic!("{fn_name} in {rel}"));
                for (call_line, args) in call_args_with_lines(fn_body, "format!(") {
                    if let Some((lit_rel_line, literal)) =
                        string_literals_with_lines(args, fn_line + call_line - 1)
                            .into_iter()
                            .next()
                    {
                        let pieces = static_format_pieces(&literal);
                        if !pieces.iter().any(|p| p.chars().any(|c| c.is_ascii_alphabetic())) {
                            continue;
                        }
                        finish_facade_count += 1;
                        if !literal_covered_with_affixes(&literal, PREFIX, SUFFIX) {
                            missing.push(format!(
                                "{rel}:{lit_rel_line}: facade {fn_name} FinishDetail {literal:?}"
                            ));
                        }
                    }
                }
            }
            if let Some((fn_line, fn_body)) = fn_body_with_line(&prod, "check_solid") {
                for (call_line, args) in call_args_with_lines(fn_body, "format!(") {
                    if let Some((lit_rel_line, literal)) =
                        string_literals_with_lines(args, fn_line + call_line - 1)
                            .into_iter()
                            .next()
                    {
                        let stripped = literal.strip_prefix("{op}: ").unwrap_or(&literal);
                        finish_facade_count += 1;
                        if !literal_covered_with_affixes(stripped, PREFIX, SUFFIX) {
                            missing.push(format!(
                                "{rel}:{lit_rel_line}: facade check_solid FinishDetail {literal:?}"
                            ));
                        }
                    }
                }
            }
            let mut kscan = 0usize;
            while let Some(rel_at) = prod[kscan..].find("const CHAMFER_") {
                let at = kscan + rel_at;
                let part = &prod[at + "const ".len()..];
                let cname = part
                    .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .next()
                    .unwrap_or("");
                if cname.ends_with("_REFUSAL") {
                    if let Some(semi) = part.find(';') {
                        let c_line = 1 + prod[..at].bytes().filter(|&b| b == b'\n').count();
                        for (lit_line, literal) in string_literals_with_lines(&part[..semi], c_line)
                        {
                            finish_facade_count += 1;
                            if !literal_covered_with_affixes(&literal, PREFIX, SUFFIX) {
                                missing.push(format!(
                                    "{rel}:{lit_line}: facade {cname} FinishDetail {literal:?}"
                                ));
                            }
                        }
                    }
                }
                kscan = at + "const ".len();
            }
        }
    }
    assert!(
        shell_detail_count >= 9,
        "expected at least 9 ShellDetail reasons in vendor/csg_brep_model/src/, found {shell_detail_count}"
    );
    assert!(
        finish_facade_count >= 15,
        "expected at least 15 facade FinishDetail sentences in vendor/csg_brep_model/src/ops.rs, found {finish_facade_count}"
    );

    // --- 4. Chamfer chain sentences (CHAMFER_AS_BEFORE and chain_words in mesh_engine.rs) ---
    let mesh_engine_path = root.join("crates/engine/src/mesh_engine.rs");
    let mesh_engine_raw = std::fs::read_to_string(&mesh_engine_path).unwrap();
    let mesh_engine_prod = strip_cfg_test_items(&mesh_engine_raw);

    // 4a. CHAMFER_AS_BEFORE constant.
    let as_before_at = mesh_engine_prod
        .find("const CHAMFER_AS_BEFORE")
        .expect("const CHAMFER_AS_BEFORE in mesh_engine.rs");
    let as_before_end = scan_until_semi(mesh_engine_prod.as_bytes(), as_before_at);
    let as_before_line =
        1 + mesh_engine_prod[..as_before_at].bytes().filter(|&b| b == b'\n').count();
    let (cab_line, cab_lit) = string_literals_with_lines(
        &mesh_engine_prod[as_before_at..as_before_end],
        as_before_line,
    )
    .into_iter()
    .next()
    .expect("CHAMFER_AS_BEFORE literal");
    let expected_cab = format!("approximate: {cab_lit}");
    if !SETTLE_OUTCOMES.iter().any(|o| o.text == expected_cab) {
        missing.push(format!(
            "crates/engine/src/mesh_engine.rs:{cab_line}: CHAMFER_AS_BEFORE {cab_lit:?}"
        ));
    }

    // 4b. Parse chamfer_chain_entry exclusions and as_before_offered variants.
    let (_, entry_body) =
        fn_body_with_line(&mesh_engine_prod, "chamfer_chain_entry").expect("chamfer_chain_entry");
    let mut excluded_by_chain: std::collections::HashSet<String> = given_up_variants.clone();
    for part in entry_body.split("Approximation::").skip(1) {
        let vname = part
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .next()
            .unwrap_or("");
        if !vname.is_empty() {
            excluded_by_chain.insert(vname.to_string());
        }
    }
    let chain_variants: Vec<&String> = all_variants
        .iter()
        .filter(|v| !excluded_by_chain.contains(v.as_str()))
        .collect();

    let (_, offered_body) =
        fn_body_with_line(&mesh_engine_prod, "as_before_offered").expect("as_before_offered");
    let mut link3_variants: Vec<String> = Vec::new();
    for part in offered_body.split("Approximation::").skip(1) {
        let vname = part
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .next()
            .unwrap_or("");
        // FinishDetail's CHAMFER_SIZE_REFUSALS[0] uses CHAMFER_AS_BEFORE, not chain_words.
        if !vname.is_empty() && vname != "FinishDetail" && !link3_variants.contains(&vname.to_string()) {
            link3_variants.push(vname.to_string());
        }
    }

    // 4c. Parse fn chain_words: format template + every link sentence literal.
    let (cw_line, cw_body) =
        fn_body_with_line(&mesh_engine_prod, "chain_words").expect("chain_words");
    let cw_lits = string_literals_with_lines(cw_body, cw_line);
    let (fmt_line, fmt_tmpl) = cw_lits
        .iter()
        .find(|(_, s)| s.contains("{}") && s.contains("{built}"))
        .expect("format template in chain_words")
        .clone();
    let (fmt_prefix, fmt_rest) = fmt_tmpl.split_once("{}").unwrap();
    let (fmt_mid, fmt_suffix) = fmt_rest.split_once("{built}").unwrap();
    let link_lits: Vec<(usize, String)> = cw_lits
        .into_iter()
        .filter(|(_, s)| s.len() >= 10 && *s != fmt_tmpl)
        .collect();
    assert!(
        link_lits.len() >= 2,
        "expected at least 2 link sentences in chain_words, found {}",
        link_lits.len()
    );
    for (idx, (link_line, link_str)) in link_lits.iter().enumerate() {
        // Branch 0 is `if as_before` (link 3); branch 1 is `else` (link 2); any branch >= 2 is a
        // new link that must also be covered in SETTLE_OUTCOMES.
        if idx == 0 {
            for vname in &link3_variants {
                if let Some(reason_str) = fixed_reasons.get(vname) {
                    let expected = format!(
                        "approximate: {fmt_prefix}{}{fmt_mid}{link_str}{fmt_suffix}",
                        reason_str.trim_end_matches('.')
                    );
                    if !SETTLE_OUTCOMES.iter().any(|o| o.text == expected) {
                        missing.push(format!(
                            "crates/engine/src/mesh_engine.rs:{link_line} (template :{fmt_line}): chain_words({vname}, as_before=true) missing: {expected:?}"
                        ));
                    }
                }
            }
        } else if idx == 1 {
            for vname in &chain_variants {
                if let Some(reason_str) = fixed_reasons.get(vname.as_str()) {
                    let expected = format!(
                        "approximate: {fmt_prefix}{}{fmt_mid}{link_str}{fmt_suffix}",
                        reason_str.trim_end_matches('.')
                    );
                    if !SETTLE_OUTCOMES.iter().any(|o| o.text == expected) {
                        missing.push(format!(
                            "crates/engine/src/mesh_engine.rs:{link_line} (template :{fmt_line}): chain_words({vname}, as_before=false) missing: {expected:?}"
                        ));
                    }
                } else if payload_variants.contains(vname.as_str()) {
                    let want_prefix = format!("approximate: {fmt_prefix}");
                    let want_suffix = format!("{fmt_mid}{link_str}{fmt_suffix}");
                    let key_hint = format!("ChamferChainAtSize{vname}");
                    let ok = SETTLE_OUTCOMES.iter().any(|o| {
                        o.key == key_hint
                            && o.text.starts_with(&want_prefix)
                            && o.text.ends_with(&want_suffix)
                    });
                    if !ok {
                        missing.push(format!(
                            "crates/engine/src/mesh_engine.rs:{link_line} (template :{fmt_line}): chain_words({vname}, as_before=false) not in SETTLE_OUTCOMES ({key_hint})"
                        ));
                    }
                }
            }
        } else {
            let want_suffix = format!("{fmt_mid}{link_str}{fmt_suffix}");
            if !SETTLE_OUTCOMES.iter().any(|o| o.text.ends_with(&want_suffix)) {
                missing.push(format!(
                    "crates/engine/src/mesh_engine.rs:{link_line}: new chain_words link sentence not in SETTLE_OUTCOMES: {link_str:?}"
                ));
            }
        }
    }

    // --- 5. Worker composed texts: DisplayWorker::on_exit × solid_worker::Exit ---
    let dw_raw =
        std::fs::read_to_string(root.join("crates/engine/src/display_worker.rs")).unwrap();
    let dw_prod = strip_cfg_test_items(&dw_raw);
    let (on_exit_line, on_exit_body) =
        fn_body_with_line(&dw_prod, "on_exit").expect("Shared::on_exit in display_worker.rs");
    let (oe_fmt_line, oe_fmt) = string_literals_with_lines(on_exit_body, on_exit_line)
        .into_iter()
        .find(|(_, s)| s.contains("{name}") && s.contains("{exit}"))
        .expect("format template in Shared::on_exit");
    let mut worker_names: Vec<(usize, String)> = Vec::new();
    for (call_line, args) in call_args_with_lines(&dw_prod, ".on_exit(") {
        if let Some((lit_line, name)) = string_literals_with_lines(args, call_line).into_iter().next()
        {
            worker_names.push((lit_line, name));
        }
    }
    assert!(
        worker_names.len() >= 2,
        "expected at least 2 .on_exit(...) callers in display_worker.rs, found {worker_names:?}"
    );

    let worker_raw = std::fs::read_to_string(root.join("crates/worker/src/lib.rs")).unwrap();
    let worker_prod = strip_cfg_test_items(&worker_raw);
    let exit_enum_at = worker_prod
        .find("pub enum Exit")
        .expect("pub enum Exit in crates/worker/src/lib.rs");
    let exit_open = exit_enum_at + worker_prod[exit_enum_at..].find('{').unwrap();
    let exit_end = scan_matching_delim(worker_prod.as_bytes(), exit_open, b'{', b'}');
    let exit_variants: Vec<String> = worker_prod[exit_open + 1..exit_end - 1]
        .lines()
        .filter_map(|l| {
            let v = l
                .trim()
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .next()
                .unwrap_or("");
            (!v.is_empty()).then(|| v.to_string())
        })
        .collect();
    let (disp_line, disp_body) =
        fn_body_with_line(&worker_prod, "fmt").expect("Display::fmt for Exit");
    let exit_words = string_literals_with_lines(disp_body, disp_line);
    assert_eq!(
        exit_words.len(),
        exit_variants.len(),
        "Exit variants {exit_variants:?} vs Display strings {exit_words:?}"
    );
    for (name_line, name) in &worker_names {
        for (word_line, word) in &exit_words {
            let msg = oe_fmt.replace("{name}", name).replace("{exit}", word);
            let expected = format!("approximate: {msg}");
            if !SETTLE_OUTCOMES.iter().any(|o| o.text == expected) {
                missing.push(format!(
                    "crates/engine/src/display_worker.rs:{name_line} (template :{oe_fmt_line}) × crates/worker/src/lib.rs:{word_line}: {expected:?}"
                ));
            }
        }
    }

    assert!(
        missing.is_empty(),
        "engine approximation reasons missing from SETTLE_OUTCOMES:\n{}",
        missing.join("\n")
    );
}

#[derive(Clone, Copy)]
struct BodyShape {
    name: &'static str,
    /// (measure, body_mass, mass_note) during preview.
    preview: (&'static str, &'static str, &'static str),
    /// (measure, body_mass, mass_note) after settle (for non-failed settles).
    settled: (&'static str, &'static str, &'static str),
    /// Whether both preview and settled figures fit `main`'s 42 / 20 / 42 slots.
    figures_fit_main: bool,
}

const BODY_SHAPES: &[BodyShape] = &[
    // 1-row measure, 1-row mass_note (fits main).
    BodyShape {
        name: "1-row measure & 1-row note",
        preview: (
            "about 1 x 2 x 3 mm, about 6 mm3",
            "Mass about 0.006 g",
            "about 22 mm2, centre (0, 0, 0)",
        ),
        settled: (
            "1 x 2 x 3 mm, volume 6 mm3",
            "Mass 0.006 g",
            "area 22 mm2, centre (0, 0, 0)",
        ),
        figures_fit_main: true,
    },
    // 2-row -> 1-row shrinking transition inside fitting slots (like probe-ordinary / probe-tiny-box).
    BodyShape {
        name: "2-row to 1-row ordinary (40x20x10)",
        preview: (
            "about 40 x 20 x 10 mm, about 8000 mm3",
            "Mass about 8 g",
            "about 2800 mm2, centre (0, 0, 0) (approximate)",
        ),
        settled: (
            "40 x 20 x 10 mm, volume 8000 mm3",
            "Mass 8 g",
            "area 2800 mm2, centre (0, 0, 0)",
        ),
        figures_fit_main: true,
    },
    // 2-row measure & 2-row mass_note throughout (like Loft 1 in demos/v0.14.sh).
    BodyShape {
        name: "2-row measure & 2-row note (Loft 1)",
        preview: (
            "about 24 x 36 x 24 mm, about 14658 mm3",
            "Mass about 14.658 g",
            "about 3826 mm2, centre (0, 17.5, 0) (approximate)",
        ),
        settled: (
            "about 24 x 36 x 24 mm, about 14658 mm3",
            "Mass about 14.658 g",
            "about 3826 mm2, centre (0, 17.5, 0) (approximate)",
        ),
        figures_fit_main: true,
    },
    // 3+ row measure & 3+ row mass_note (like box3 / 99999.999 Extrude — does NOT fit main).
    BodyShape {
        name: "3-row measure & 3-row note (box3 / 99999 Extrude)",
        preview: (
            "about 100000000 x 120000000 x 60000000 mm, about 1600000000000000 mm3",
            "Mass about 1600000000 kg",
            "about 62400000000000000 mm2, centre (-10000000, 60000000, 0) (approximate)",
        ),
        settled: (
            "99999.999 x 99999.999 x 99999.999 mm, volume 999999970000000 mm3",
            "Mass 999999970 kg",
            "area 59999999000 mm2, centre (-123456.789, -234567.891, -345678.912)",
        ),
        figures_fit_main: false,
    },
    // 4-row measure & 2-row mass shrinking to 3-row measure & 1-row mass while same item selected (law 4).
    BodyShape {
        name: "4-row to 3-row shrinking long figures (law 4 hold)",
        preview: (
            "about 100000000 x 120000000 x 60000000 mm, about 719999999999999966445568 mm3",
            "Mass about 720000000000000000 kg",
            "about 62400000000000000 mm2, centre (-5519117041771.272, -5519117041771.272, -5519117041771.272) (approximate)",
        ),
        settled: (
            "about 100000000 x 120000000 x 60000000 mm, about 1600000000000000 mm3",
            "Mass about 1600000000 kg",
            "about 62400000000000000 mm2, centre (-10000000, 60000000, 0) (approximate)",
        ),
        figures_fit_main: false,
    },
];

const TRACKED_READOUTS: [&str; 4] = ["measure", "body_mass", "mass_note", "build_state"];
const TRACKED_FIELDS: [&str; 9] = [
    "position_heading",
    "pos_x",
    "pos_y",
    "pos_z",
    "rot_x",
    "rot_y",
    "rot_z",
    "density",
    "colour_row",
];

fn rect_of(cx: &Cx, app: &App, name: &str) -> Rect {
    app.ui.widget(cx, &[LiveId::from_str(name)]).area().rect(cx)
}

fn measure_rows(cx: &mut Cx, app: &App, label_name: &str, width: f64, text: &str) -> (usize, f64) {
    let label = app.ui.label(cx, &[LiveId::from_str(label_name)]);
    let inner = label.borrow().unwrap();
    let scale = inner.draw_text.font_scale as f64;
    let step = (inner
        .draw_text
        .layout(cx, 0., 0., None, false, Align::default(), "A\nB")
        .size_in_lpxs
        .height
        - inner
            .draw_text
            .layout(cx, 0., 0., None, false, Align::default(), "A")
            .size_in_lpxs
            .height) as f64
        * scale;
    if text.is_empty() {
        return (0, step);
    }
    let laid = inner
        .draw_text
        .layout(cx, 0., 0., Some(width as f32), true, Align::default(), text);
    (laid.rows.len(), step)
}

/// Build a single-line string whose drawn width in `label_name` lies strictly inside
/// `(lo, hi)` lpxs (for testing the 3-point wrap band on Frame 1 of a fresh `App`).
fn text_in_width_band(cx: &mut Cx, app: &App, label_name: &str, lo: f64, hi: f64) -> String {
    let measure_w = |cx: &mut Cx, s: &str| -> f64 {
        let label = app.ui.label(cx, &[LiveId::from_str(label_name)]);
        let inner = label.borrow().unwrap();
        let scale = inner.draw_text.font_scale as f64;
        inner
            .draw_text
            .layout(cx, 0., 0., None, false, Align::default(), s)
            .size_in_lpxs
            .width as f64
            * scale
    };
    // Build a base string cleanly below `lo`, then add narrow characters (`'i'`, `'.'`, `'l'`, `'a'`, `'0'`)
    // until strictly inside `(lo, hi)`.
    let mut s = String::from("1234567890 ");
    for _ in 0..80 {
        let w = measure_w(cx, &s);
        if w > lo && w < hi {
            return s;
        }
        if w + 8.0 < lo {
            s.push_str(if s.len() % 7 == 0 { " " } else { "0" });
        } else {
            break;
        }
    }
    for _ in 0..40 {
        let w = measure_w(cx, &s);
        if w > lo && w < hi {
            return s;
        }
        if w >= hi {
            s.pop();
            continue;
        }
        // Pick a character that moves closer to the midpoint without overshooting `hi`.
        let mut best: Option<(char, f64)> = None;
        for ch in ['i', 'l', '.', ',', ' ', 't', 'r', 'a', '0'] {
            let mut cand = s.clone();
            cand.push(ch);
            let cw = measure_w(cx, &cand);
            if cw > lo && cw < hi {
                return cand;
            }
            if cw < hi && best.is_none_or(|(_, bw)| cw > bw) {
                best = Some((ch, cw));
            }
        }
        if let Some((ch, _)) = best {
            s.push(ch);
        } else {
            break;
        }
    }
    let w = measure_w(cx, &s);
    panic!("could not build a single-line text in width band ({lo}, {hi}) (got {s:?}, w={w:.3})");
}

#[test]
fn settle_keeps_fitting_panels_still_and_only_grows_non_fitting_ones() {
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let id_a = app.s.doc.add(ShapeKind::Box);
    let id_b = app.s.doc.add(ShapeKind::Box);
    for id in [id_a, id_b] {
        let mesh = MeshEngine::new().build(&app.s.doc.solid_of(id).unwrap());
        assert_eq!(app.s.accept_body(id, mesh), None);
    }
    app.s.set_input_rows(vec![id_a]);
    app.refresh_panels(&mut cx);

    let mut target = UiCheckTarget::new(&mut cx);
    let body = app.ui.widget(&cx, ids!(body));

    // Measure font step once.
    target.draw(&mut cx, &body, dvec2(1320., 1050.));
    let (_, row_step) = measure_rows(&mut cx, &app, "build_state", 220., "A");

    // Measure the never-grown baseline position of every readout and field on a clean App for
    // each window width, so every Law 3 row checks absolute place as well as zero movement
    // (propsrows1 item 3).
    let mut baselines: std::collections::BTreeMap<i32, (Vec<f64>, Vec<f64>)> =
        std::collections::BTreeMap::new();
    for &win_w in &WINDOW_WIDTHS {
        let (mut bcx, mut bapp) = crate::tests::widget_tree_without_a_window();
        let bid = bapp.s.doc.add(ShapeKind::Box);
        let bmesh = MeshEngine::new().build(&bapp.s.doc.solid_of(bid).unwrap());
        assert_eq!(bapp.s.accept_body(bid, bmesh), None);
        bapp.s.set_input_rows(vec![bid]);
        bapp.refresh_panels(&mut bcx);
        for slot in [ids!(size_note_slot), ids!(mass_note_slot)] {
            bapp.ui.widget(&bcx, slot).set_visible(&mut bcx, true);
        }
        bapp.ui.widget(&bcx, ids!(measure)).set_visible(&mut bcx, true);
        bapp.ui.widget(&bcx, ids!(mass_note)).set_visible(&mut bcx, true);
        bapp.ui.widget(&bcx, ids!(rebuild)).set_visible(&mut bcx, false);
        bapp.ui.label(&bcx, ids!(measure)).set_text(&mut bcx, BODY_SHAPES[0].settled.0);
        bapp.ui.label(&bcx, ids!(body_mass)).set_text(&mut bcx, BODY_SHAPES[0].settled.1);
        bapp.ui.label(&bcx, ids!(mass_note)).set_text(&mut bcx, BODY_SHAPES[0].settled.2);
        bapp.ui.label(&bcx, ids!(build_state)).set_text(&mut bcx, "");
        let mut bt = UiCheckTarget::new(&mut bcx);
        let bbody = bapp.ui.widget(&bcx, ids!(body));
        for _ in 0..3 {
            bt.draw(&mut bcx, &bbody, dvec2(win_w, 1050.));
        }
        let br: Vec<f64> = TRACKED_READOUTS
            .iter()
            .map(|n| rect_of(&bcx, &bapp, n).pos.y)
            .collect();
        let bf: Vec<f64> = TRACKED_FIELDS
            .iter()
            .map(|n| rect_of(&bcx, &bapp, n).pos.y)
            .collect();
        baselines.insert(win_w as i32, (br, bf));
    }

    // Build two real worker-failure meshes once via DisplayWorker (workersay1) so section 1d
    // verifies through refresh_panels that Properties offers Rebuild beside WorkerStart and
    // WorkerStopped and settles cleanly on Frame 1.
    let make_worker_mesh = |fail: fn(&solid_engine::DisplayWorker), label: &str| {
        let (tx, rx) = std::sync::mpsc::channel();
        let worker = solid_engine::DisplayWorker::new(move || {
            let _ = tx.send(());
        });
        fail(&worker);
        let solid = solid_engine::Solid::Box {
            size: [40., 20., 10.],
        };
        worker.submit(solid_engine::Job {
            revision: 1,
            bodies: vec![(1, solid)],
        });
        for _ in 0..8 {
            rx.recv_timeout(crate::worker_failures::GATE_WAIT)
                .unwrap_or_else(|_| panic!("timed out waiting for {label}"));
            while let Some((reply, final_answer)) = worker.poll() {
                if final_answer {
                    return reply.bodies[0].1.as_ref().expect(label).clone();
                }
            }
        }
        panic!("{label} did not produce a final answer within 8 wakes");
    };
    let ws_mesh = make_worker_mesh(solid_engine::DisplayWorker::fail_next_exact_start, "WorkerStart");
    let wp_mesh = make_worker_mesh(solid_engine::DisplayWorker::panic_next_exact_stage, "WorkerStopped");

    let mut total_rows = 0usize;
    let mut law3_rows = 0usize;
    let mut law4_rows = 0usize;
    let mut failed_rows = 0usize;
    let mut failures = Vec::new();
    let mut law4_moves: std::collections::BTreeMap<String, f64> = std::collections::BTreeMap::new();

    for &win_w in &WINDOW_WIDTHS {
        let (base_readouts, base_fields) = &baselines[&(win_w as i32)];
        for shape in BODY_SHAPES {
            for outcome in SETTLE_OUTCOMES {
                total_rows += 1;
                // Switch selection to id_b and back to id_a so each cell starts with a fresh item hold.
                app.s.set_input_rows(vec![id_b]);
                app.refresh_panels(&mut cx);
                app.s.set_input_rows(vec![id_a]);
                app.refresh_panels(&mut cx);

                // Preview state: 2-row "(checking exact geometry: the exact body is still being built)"
                for slot in [ids!(size_note_slot), ids!(mass_note_slot)] {
                    app.ui.widget(&cx, slot).set_visible(&mut cx, true);
                }
                app.ui.widget(&cx, ids!(measure)).set_visible(&mut cx, true);
                app.ui.widget(&cx, ids!(mass_note)).set_visible(&mut cx, true);
                app.ui.widget(&cx, ids!(rebuild)).set_visible(&mut cx, false);
                app.ui.label(&cx, ids!(measure)).set_text(&mut cx, shape.preview.0);
                app.ui.label(&cx, ids!(body_mass)).set_text(&mut cx, shape.preview.1);
                app.ui.label(&cx, ids!(mass_note)).set_text(&mut cx, shape.preview.2);
                app.ui.label(&cx, ids!(build_state)).set_text(
                    &mut cx,
                    "(checking exact geometry: the exact body is still being built)",
                );
                for _ in 0..3 {
                    target.draw(&mut cx, &body, dvec2(win_w, 1050.));
                }
                let before_readouts: Vec<Rect> = TRACKED_READOUTS
                    .iter()
                    .map(|n| rect_of(&cx, &app, n))
                    .collect();
                let before_fields: Vec<Rect> = TRACKED_FIELDS
                    .iter()
                    .map(|n| rect_of(&cx, &app, n))
                    .collect();

                // Apply settled outcome on the SAME selected item (id_a).
                if outcome.failed {
                    for slot in [ids!(size_note_slot), ids!(mass_note_slot)] {
                        app.ui.widget(&cx, slot).set_visible(&mut cx, false);
                    }
                    app.ui.label(&cx, ids!(body_mass)).set_text(&mut cx, "");
                } else {
                    app.ui.label(&cx, ids!(measure)).set_text(&mut cx, shape.settled.0);
                    app.ui.label(&cx, ids!(body_mass)).set_text(&mut cx, shape.settled.1);
                    app.ui.label(&cx, ids!(mass_note)).set_text(&mut cx, shape.settled.2);
                }
                app.ui.widget(&cx, ids!(rebuild)).set_visible(&mut cx, outcome.rebuild);
                app.ui.label(&cx, ids!(build_state)).set_text(&mut cx, outcome.text);
                for _ in 0..3 {
                    target.draw(&mut cx, &body, dvec2(win_w, 1050.));
                }

                let after_readouts: Vec<Rect> = TRACKED_READOUTS
                    .iter()
                    .map(|n| rect_of(&cx, &app, n))
                    .collect();
                let after_fields: Vec<Rect> = TRACKED_FIELDS
                    .iter()
                    .map(|n| rect_of(&cx, &app, n))
                    .collect();

                // Determine whether build_state fits main's base slot (3 rows when !failed, 8 when failed).
                let bs_w = after_readouts[3].size.x.max(1.0);
                let (bs_rows, _) = measure_rows(&mut cx, &app, "build_state", bs_w, outcome.text);
                let bs_cap = if outcome.failed { 8 } else { 3 };
                let fits_main = shape.figures_fit_main && bs_rows <= bs_cap;

                let mut row_problems = Vec::new();
                // Check every visible settled readout is shown whole inside readouts and not overlapping below.
                let readouts_rect = rect_of(&cx, &app, "readouts");
                if !outcome.failed {
                    for (idx, (name, slot, below)) in [
                        ("measure", "size_note_slot", "body_mass"),
                        ("mass_note", "mass_note_slot", "build_state"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let r = after_readouts[if idx == 0 { 0 } else { 2 }];
                        let s = rect_of(&cx, &app, slot);
                        let b = rect_of(&cx, &app, below);
                        if r.pos.y + r.size.y > s.pos.y + s.size.y + 0.5 {
                            row_problems.push(format!("{name} clipped by {slot} ({r:?} vs {s:?})"));
                        }
                        if b.size.y > 0.0 && b.pos.y < r.pos.y + r.size.y - 0.5 {
                            row_problems.push(format!("{name} overlaps {below} ({r:?} vs {b:?})"));
                        }
                    }
                    let bm_r = after_readouts[1];
                    let bm_text = app.ui.label(&cx, ids!(body_mass)).text();
                    let (bm_rows, _) =
                        measure_rows(&mut cx, &app, "body_mass", bm_r.size.x, &bm_text);
                    if bm_rows > 1 && bm_r.size.y < (bm_rows as f64 - 1.0) * row_step + 19.0 - 0.5 {
                        row_problems.push(format!("body_mass clipped ({bm_rows} rows in {bm_r:?})"));
                    }
                }
                if !outcome.text.is_empty() {
                    let bs_r = after_readouts[3];
                    if bs_r.pos.y + bs_r.size.y > readouts_rect.pos.y + readouts_rect.size.y + 0.5 {
                        row_problems.push(format!(
                            "build_state clipped by readouts ({bs_r:?} vs {readouts_rect:?})"
                        ));
                    }
                    let ph = after_fields[0];
                    if ph.pos.y < bs_r.pos.y + bs_r.size.y - 0.5 {
                        row_problems.push(format!(
                            "build_state overlaps position_heading ({bs_r:?} vs {ph:?})"
                        ));
                    }
                }

                if fits_main {
                    law3_rows += 1;
                    // Law 3: NO readout top and NO field below readouts may move, AND every top
                    // must stand at the never-grown baseline (propsrows1 item 3).
                    if !outcome.failed {
                        for (i, name) in TRACKED_READOUTS.iter().enumerate() {
                            let dy = after_readouts[i].pos.y - before_readouts[i].pos.y;
                            if dy.abs() > 0.01 {
                                row_problems.push(format!(
                                    "law 3: readout {name} top moved by {dy:+.2} px ({:.1} -> {:.1})",
                                    before_readouts[i].pos.y, after_readouts[i].pos.y
                                ));
                            }
                            let drift = after_readouts[i].pos.y - base_readouts[i];
                            if drift.abs() > 0.01 {
                                row_problems.push(format!(
                                    "law 3: readout {name} off baseline by {drift:+.2} px (at {:.1}, baseline {:.1})",
                                    after_readouts[i].pos.y, base_readouts[i]
                                ));
                            }
                        }
                    }
                    for (i, name) in TRACKED_FIELDS.iter().enumerate() {
                        let dy = after_fields[i].pos.y - before_fields[i].pos.y;
                        if dy.abs() > 0.01 {
                            row_problems.push(format!(
                                "law 3: field {name} moved by {dy:+.2} px ({:.1} -> {:.1})",
                                before_fields[i].pos.y, after_fields[i].pos.y
                            ));
                        }
                        let drift_before = before_fields[i].pos.y - base_fields[i];
                        let drift_after = after_fields[i].pos.y - base_fields[i];
                        if drift_before.abs() > 0.01 || drift_after.abs() > 0.01 {
                            row_problems.push(format!(
                                "law 3: field {name} off never-grown baseline (before {:.1}, after {:.1}, baseline {:.1})",
                                before_fields[i].pos.y, after_fields[i].pos.y, base_fields[i]
                            ));
                        }
                    }
                } else {
                    law4_rows += 1;
                    // Law 4: slots and fields may only grow (never jump up), and growth is by whole rows.
                    if !outcome.failed {
                        for (i, name) in TRACKED_READOUTS.iter().enumerate() {
                            let dy = after_readouts[i].pos.y - before_readouts[i].pos.y;
                            if dy < -0.01 {
                                row_problems.push(format!(
                                    "law 4: readout {name} jumped UP by {dy:+.2} px ({:.1} -> {:.1})",
                                    before_readouts[i].pos.y, after_readouts[i].pos.y
                                ));
                            }
                        }
                    }
                    for (i, name) in TRACKED_FIELDS.iter().enumerate() {
                        let dy = after_fields[i].pos.y - before_fields[i].pos.y;
                        if dy < -0.01 {
                            row_problems.push(format!(
                                "law 4: field {name} jumped UP by {dy:+.2} px ({:.1} -> {:.1})",
                                before_fields[i].pos.y, after_fields[i].pos.y
                            ));
                        } else if dy > 0.01 {
                            let rows_delta = dy / row_step;
                            if (rows_delta - rows_delta.round()).abs() > 0.05 {
                                row_problems.push(format!(
                                    "law 2: field {name} grew by {dy:+.2} px (not a whole multiple of {row_step:.2})"
                                ));
                            }
                            if i == 0 && win_w == 1320. {
                                law4_moves
                                    .entry(format!("{} | {}", shape.name, outcome.key))
                                    .or_insert(dy);
                            }
                        }
                    }
                }

                if !row_problems.is_empty() {
                    failed_rows += 1;
                    failures.push(format!(
                        "[win={win_w} | {} | {}] {}",
                        shape.name,
                        outcome.key,
                        row_problems.join("; ")
                    ));
                }
            }
        }
    }

    // --- Item 1 rows: Frame 1 of a fresh App uses drawn widths (no extra latched row) ---
    let stuck_text = SETTLE_OUTCOMES
        .iter()
        .find(|o| o.key == "Stuck")
        .unwrap()
        .text;
    let band_line = text_in_width_band(&mut cx, &app, "measure", 217.4, 219.4);
    let band_measure = format!("{band_line}\n{band_line}");
    let band_state = format!("{band_line}\n{band_line}\n{band_line}");
    for &win_w in &WINDOW_WIDTHS {
        let (_, base_fields) = &baselines[&(win_w as i32)];
        // 1a. First Rebuild of a brand-new App beside the 7-line Stuck reason (both cold and
        // after an ordinary preview draw without Rebuild).
        for (tag, pre_draw_ordinary) in [
            ("first-frame Rebuild + Stuck (cold App)", false),
            ("first-frame Rebuild + Stuck (after ordinary preview)", true),
        ] {
            total_rows += 1;
            law4_rows += 1;
            let (mut fcx, mut fapp) = crate::tests::widget_tree_without_a_window();
            let fid = fapp.s.doc.add(ShapeKind::Box);
            let fmesh = MeshEngine::new().build(&fapp.s.doc.solid_of(fid).unwrap());
            assert_eq!(fapp.s.accept_body(fid, fmesh), None);
            fapp.s.set_input_rows(vec![fid]);
            fapp.refresh_panels(&mut fcx);
            let mut ft = UiCheckTarget::new(&mut fcx);
            let fbody = fapp.ui.widget(&fcx, ids!(body));
            if pre_draw_ordinary {
                fapp.ui.widget(&fcx, ids!(rebuild)).set_visible(&mut fcx, false);
                fapp.ui.label(&fcx, ids!(build_state)).set_text(
                    &mut fcx,
                    "(checking exact geometry: the exact body is still being built)",
                );
                ft.draw(&mut fcx, &fbody, dvec2(win_w, 1050.));
            }
            fapp.ui.widget(&fcx, ids!(rebuild)).set_visible(&mut fcx, true);
            fapp.ui.label(&fcx, ids!(build_state)).set_text(&mut fcx, stuck_text);
            ft.draw(&mut fcx, &fbody, dvec2(win_w, 1050.));
            let ph_f1 = rect_of(&fcx, &fapp, "position_heading").pos.y;
            let bsr_f1 = rect_of(&fcx, &fapp, "build_state_row").size.y;
            for _ in 0..2 {
                ft.draw(&mut fcx, &fbody, dvec2(win_w, 1050.));
            }
            let ph_f3 = rect_of(&fcx, &fapp, "position_heading").pos.y;
            let bsr_f3 = rect_of(&fcx, &fapp, "build_state_row").size.y;
            let expected_ph = base_fields[0] + 4.0 * row_step;
            let expected_bsr = 74.0 + 4.0 * row_step;
            let mut probs = Vec::new();
            if (ph_f1 - expected_ph).abs() > 0.5 || (ph_f3 - expected_ph).abs() > 0.5 {
                probs.push(format!(
                    "first Rebuild Stuck position_heading f1={ph_f1:.1} f3={ph_f3:.1}, expected {expected_ph:.1} (+4 rows above {:.1})",
                    base_fields[0]
                ));
            }
            if (bsr_f1 - expected_bsr).abs() > 0.5 || (bsr_f3 - expected_bsr).abs() > 0.5 {
                probs.push(format!(
                    "first Rebuild Stuck build_state_row f1={bsr_f1:.1} f3={bsr_f3:.1}, expected {expected_bsr:.1}"
                ));
            }
            if !probs.is_empty() {
                failed_rows += 1;
                failures.push(format!("[win={win_w} | {tag}] {}", probs.join("; ")));
            }
        }

        // 1b. First click of a brand-new App with text in the 3-point band (217..220 px).
        total_rows += 1;
        law3_rows += 1;
        let (mut fcx, mut fapp) = crate::tests::widget_tree_without_a_window();
        let fid = fapp.s.doc.add(ShapeKind::Box);
        let fmesh = MeshEngine::new().build(&fapp.s.doc.solid_of(fid).unwrap());
        assert_eq!(fapp.s.accept_body(fid, fmesh), None);
        fapp.s.set_input_rows(vec![fid]);
        fapp.refresh_panels(&mut fcx);
        fapp.ui.widget(&fcx, ids!(measure)).set_visible(&mut fcx, true);
        fapp.ui.widget(&fcx, ids!(mass_note)).set_visible(&mut fcx, true);
        fapp.ui.widget(&fcx, ids!(rebuild)).set_visible(&mut fcx, false);
        fapp.ui.label(&fcx, ids!(measure)).set_text(&mut fcx, &band_measure);
        fapp.ui.label(&fcx, ids!(body_mass)).set_text(&mut fcx, "Mass 8 g");
        fapp.ui.label(&fcx, ids!(mass_note)).set_text(&mut fcx, "area 2800 mm2, centre (0, 0, 0)");
        fapp.ui.label(&fcx, ids!(build_state)).set_text(&mut fcx, &band_state);
        let mut ft = UiCheckTarget::new(&mut fcx);
        let fbody = fapp.ui.widget(&fcx, ids!(body));
        ft.draw(&mut fcx, &fbody, dvec2(win_w, 1050.));
        let ph_f1 = rect_of(&fcx, &fapp, "position_heading").pos.y;
        let sm_f1 = rect_of(&fcx, &fapp, "size_note_slot").size.y;
        let bsr_f1 = rect_of(&fcx, &fapp, "build_state_row").size.y;
        for _ in 0..2 {
            ft.draw(&mut fcx, &fbody, dvec2(win_w, 1050.));
        }
        let ph_f3 = rect_of(&fcx, &fapp, "position_heading").pos.y;
        let mut probs = Vec::new();
        if (ph_f1 - base_fields[0]).abs() > 0.01 || (ph_f3 - base_fields[0]).abs() > 0.01 {
            probs.push(format!(
                "first-click 3-pt band grew panel: ph f1={ph_f1:.1} f3={ph_f3:.1}, baseline {:.1} (size_slot={sm_f1:.1}, bs_row={bsr_f1:.1})",
                base_fields[0]
            ));
        }
        if !probs.is_empty() {
            failed_rows += 1;
            failures.push(format!(
                "[win={win_w} | first-click 3-point band] {}",
                probs.join("; ")
            ));
        }

        // 1c. Rebuild button padding other than the theme's (5 a side and 14 a side), with a
        // text in the band between the button's real slot width and the old 12-px-padding width
        // (rebuildpad1, review DP finding): Frame 1 must equal the settled frame.
        let rb_text_w = {
            let rb = app.ui.button(&cx, ids!(rebuild));
            let inner = rb.borrow().unwrap();
            inner
                .draw_text
                .layout(&mut cx, 0., 0., None, false, Align::default(), inner.text.as_ref())
                .size_in_lpxs
                .width as f64
                * inner.draw_text.font_scale as f64
        };
        let old_12_slot = 220.0 - (rb_text_w + 12.0 + 4.0);
        for (pad_side, band_lo, band_hi, expected_extra) in [
            // Narrower padding (5 a side -> slot ~159.8 vs old 157.8): 3 lines fit at 5 a side
            // (+0 extra rows), whereas the old 12-px constant wraps them to 6 lines (+3 latched).
            (5.0_f64, old_12_slot + 0.3, 220.0 - (rb_text_w + 10.0 + 4.0) - 0.3, 0usize),
            // Wider padding (14 a side -> slot ~141.8 vs old 157.8): 3 lines wrap to 6 lines
            // (+3 extra rows) on Frame 1; old 12-px constant draws 74.0 on Frame 1 then 131.6 on Frame 3.
            (14.0_f64, 220.0 - (rb_text_w + 28.0 + 4.0) + 3.0, old_12_slot - 3.0, 3usize),
        ] {
            total_rows += 1;
            if expected_extra == 0 {
                law3_rows += 1;
            } else {
                law4_rows += 1;
            }
            let pad_line = text_in_width_band(&mut cx, &app, "build_state", band_lo, band_hi);
            let pad_state = format!("{pad_line}\n{pad_line}\n{pad_line}");
            let (mut fcx, mut fapp) = crate::tests::widget_tree_without_a_window();
            let fid = fapp.s.doc.add(ShapeKind::Box);
            let fmesh = MeshEngine::new().build(&fapp.s.doc.solid_of(fid).unwrap());
            assert_eq!(fapp.s.accept_body(fid, fmesh), None);
            fapp.s.set_input_rows(vec![fid]);
            fapp.refresh_panels(&mut fcx);
            let mut rb = fapp.ui.button(&fcx, ids!(rebuild));
            let pad = Inset { left: pad_side, right: pad_side, top: 3.0, bottom: 3.0 };
            let fcx_ref = &mut fcx;
            script_apply_eval!(fcx_ref, rb, {
                padding: #(pad)
            });
            fapp.ui.widget(&fcx, ids!(rebuild)).set_visible(&mut fcx, true);
            fapp.ui.label(&fcx, ids!(build_state)).set_text(&mut fcx, &pad_state);
            let mut ft = UiCheckTarget::new(&mut fcx);
            let fbody = fapp.ui.widget(&fcx, ids!(body));
            ft.draw(&mut fcx, &fbody, dvec2(win_w, 1050.));
            let ph_f1 = rect_of(&fcx, &fapp, "position_heading").pos.y;
            let bsr_f1 = rect_of(&fcx, &fapp, "build_state_row").size.y;
            let rb_f1 = rect_of(&fcx, &fapp, "rebuild").size.x;
            for _ in 0..2 {
                ft.draw(&mut fcx, &fbody, dvec2(win_w, 1050.));
            }
            let ph_f3 = rect_of(&fcx, &fapp, "position_heading").pos.y;
            let bsr_f3 = rect_of(&fcx, &fapp, "build_state_row").size.y;
            let expected_ph = base_fields[0] + expected_extra as f64 * row_step;
            let expected_bsr = 74.0 + expected_extra as f64 * row_step;
            let mut probs = Vec::new();
            let expected_rb_w = rb_text_w + 2.0 * pad_side;
            if (rb_f1 - expected_rb_w).abs() > 0.5 {
                probs.push(format!(
                    "rebuild pad={pad_side} drawn width={rb_f1:.2}, expected {expected_rb_w:.2}"
                ));
            }
            if (ph_f1 - ph_f3).abs() > 0.01 || (ph_f1 - expected_ph).abs() > 0.5 {
                probs.push(format!(
                    "rebuild pad={pad_side} position_heading f1={ph_f1:.1} f3={ph_f3:.1}, expected {expected_ph:.1} (rb_w={rb_f1:.2})"
                ));
            }
            if (bsr_f1 - bsr_f3).abs() > 0.01 || (bsr_f1 - expected_bsr).abs() > 0.5 {
                probs.push(format!(
                    "rebuild pad={pad_side} build_state_row f1={bsr_f1:.1} f3={bsr_f3:.1}, expected {expected_bsr:.1}"
                ));
            }
            if !probs.is_empty() {
                failed_rows += 1;
                failures.push(format!(
                    "[win={win_w} | first-frame Rebuild padding={pad_side}] {}",
                    probs.join("; ")
                ));
            }
        }

        // 1d. Real DisplayWorker failures (WorkerStart and WorkerStopped) through refresh_panels
        // (workersay1): Rebuild must be visible beside the reason and Frame 1 must equal Frame 3.
        for (wlabel, wmesh, want_state) in [
            ("WorkerStart", &ws_mesh, "approximate: the exact worker could not start"),
            (
                "WorkerStopped",
                &wp_mesh,
                "approximate: The display refinement worker panicked",
            ),
        ] {
            total_rows += 1;
            law3_rows += 1;
            let (mut fcx, mut fapp) = crate::tests::widget_tree_without_a_window();
            let fid = fapp.s.doc.add(ShapeKind::Box);
            fapp.s.doc.set_shape(
                fid,
                Shape::Box {
                    width: 40.,
                    height: 20.,
                    depth: 10.,
                },
            );
            assert_eq!(fapp.s.accept_body(fid, Ok(wmesh.clone())), None);
            fapp.s.set_input_rows(vec![fid]);
            fapp.refresh_panels(&mut fcx);
            let mut probs = Vec::new();
            if !fapp.ui.widget(&fcx, ids!(rebuild)).visible() {
                probs.push(format!("{wlabel}: rebuild button is hidden"));
            }
            let got_state = fapp.ui.label(&fcx, ids!(build_state)).text();
            if got_state != want_state {
                probs.push(format!("{wlabel}: build_state={got_state:?}, expected {want_state:?}"));
            }
            let mut ft = UiCheckTarget::new(&mut fcx);
            let fbody = fapp.ui.widget(&fcx, ids!(body));
            ft.draw(&mut fcx, &fbody, dvec2(win_w, 1050.));
            let ph_f1 = rect_of(&fcx, &fapp, "position_heading").pos.y;
            let bsr_f1 = rect_of(&fcx, &fapp, "build_state_row").size.y;
            for _ in 0..2 {
                ft.draw(&mut fcx, &fbody, dvec2(win_w, 1050.));
            }
            let ph_f3 = rect_of(&fcx, &fapp, "position_heading").pos.y;
            let bsr_f3 = rect_of(&fcx, &fapp, "build_state_row").size.y;
            if (ph_f1 - ph_f3).abs() > 0.01 {
                probs.push(format!("{wlabel}: position_heading moved f1={ph_f1:.1} -> f3={ph_f3:.1}"));
            }
            if (bsr_f1 - bsr_f3).abs() > 0.01 {
                probs.push(format!("{wlabel}: build_state_row moved f1={bsr_f1:.1} -> f3={bsr_f3:.1}"));
            }
            let bs_rect = rect_of(&fcx, &fapp, "build_state");
            let rb_rect = rect_of(&fcx, &fapp, "rebuild");
            if rb_rect.size.x <= 1.0 || rb_rect.pos.x < bs_rect.pos.x + bs_rect.size.x - 0.5 {
                probs.push(format!("{wlabel}: rebuild overlaps or missing ({bs_rect:?} vs {rb_rect:?})"));
            }
            if !probs.is_empty() {
                failed_rows += 1;
                failures.push(format!("[win={win_w} | real {wlabel}] {}", probs.join("; ")));
            }
        }
    }

    // Verify selection switch resets grown slots back to main's exact baseline.
    app.s.set_input_rows(vec![id_a]);
    app.refresh_panels(&mut cx);
    app.ui.label(&cx, ids!(measure)).set_text(&mut cx, BODY_SHAPES[4].preview.0);
    for _ in 0..3 {
        target.draw(&mut cx, &body, dvec2(1320., 1050.));
    }
    let grown_pos = rect_of(&cx, &app, "position_heading").pos.y;
    app.s.set_input_rows(vec![id_b]);
    app.refresh_panels(&mut cx);
    for _ in 0..3 {
        target.draw(&mut cx, &body, dvec2(1320., 1050.));
    }
    let reset_pos = rect_of(&cx, &app, "position_heading").pos.y;
    if !(grown_pos > reset_pos + row_step - 0.5) {
        failures.push(format!(
            "selection switch did not reset grown panel: grown={grown_pos:.1} reset={reset_pos:.1}"
        ));
    }

    eprintln!(
        "[settle-table] total={total_rows} (law3={law3_rows}, law4={law4_rows}), failed={failed_rows}, row_step={row_step:.2}"
    );
    for (k, dy) in &law4_moves {
        eprintln!(
            "[settle-law4-growth] {k}: +{dy:.1} px (+{} rows)",
            (dy / row_step).round() as i32
        );
    }
    assert!(
        failures.is_empty(),
        "{failed_rows} of {total_rows} settle rows failed (first 12):\n{}",
        failures.iter().take(12).cloned().collect::<Vec<_>>().join("\n")
    );
}

/// Real documents through preview → settle (propsrows1 item 2):
/// 1. Shell wall thicker than a round beside it (40×32×20 Box, Fillet 3 all edges, Shell 4 bottom open): 4 rows (+1).
/// 2. Shell wall just over a round (80×30×80 Box, Fillet 1 all edges, Shell 1.2 bottom open): 6 rows (+3).
/// 3. The shaft (`by-hand-13-a-shaft.solid`) with Linear Pattern spacing typed to 5 (`chain_words(General, false)`): 5 rows (+2).
/// 4. Leaning Loft + Fillet 2 + Chamfer 1.98 (`CHAMFER_AS_BEFORE`, link 3): 7 rows (+4).
/// 5. Box + Chamfer 1 + Union with round-to-rect Loft (`chain_words(Explained, false)`): composed link 2 around an Explained reason.
#[test]
fn real_documents_settle_by_whole_rows_for_shell_detail_and_chamfer_chain() {
    let budget = std::time::Duration::from_secs(120);

    // 1. 40 x 32 x 20 Box, Fillet 3 on all edges, Shell 4 with bottom open.
    let shell_thicker = {
        let mut d = solid_model::Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(
            b,
            Shape::Box {
                width: 40.,
                height: 32.,
                depth: 20.,
            },
        );
        let f = d.fillet(b, 3., vec![]).unwrap();
        let s = d
            .shell(
                f,
                4.,
                Some(solid_model::FacePick {
                    point: [0., -16., 0.],
                    normal: [0., -1., 0.],
                }),
            )
            .unwrap();
        (
            d,
            s,
            "Shell wall thicker than round (40x32x20, Fillet 3, Shell 4)",
            "is thicker than the 3 mm round",
            1i32,
        )
    };

    // 2. 80 x 30 x 80 Box, Fillet 1 on all edges, Shell 1.2 with bottom open.
    let shell_just_over = {
        let mut d = solid_model::Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(
            b,
            Shape::Box {
                width: 80.,
                height: 30.,
                depth: 80.,
            },
        );
        let f = d.fillet(b, 1., vec![]).unwrap();
        let s = d
            .shell(
                f,
                1.2,
                Some(solid_model::FacePick {
                    point: [0., -15., 0.],
                    normal: [0., -1., 0.],
                }),
            )
            .unwrap();
        (
            d,
            s,
            "Shell wall just over round (80x30x80, Fillet 1, Shell 1.2)",
            "is just over the 1 mm round",
            3i32,
        )
    };

    // 3. The shaft (`by-hand-13-a-shaft.solid`) with Linear Pattern 1 spacing = 5.
    let shaft_at_5 = {
        let text = include_str!("../../../crates/model/tests/seed_off/by-hand-13-a-shaft.solid");
        let mut d = solid_model::Document::from_json(text).unwrap();
        let pat_item = d
            .items()
            .iter()
            .find(|i| i.name == "Linear Pattern 1")
            .unwrap();
        let pat = pat_item.id;
        let updated = match pat_item.kind {
            solid_model::Kind::Pattern { mut pattern, .. } => {
                match &mut pattern {
                    solid_model::PatternKind::Linear { spacing, .. }
                    | solid_model::PatternKind::LinearEdge { spacing, .. }
                    | solid_model::PatternKind::LinearCylinder { spacing, .. }
                    | solid_model::PatternKind::LinearGrid { spacing, .. } => *spacing = 5.,
                    other => panic!("unexpected pattern kind: {other:?}"),
                }
                pattern
            }
            ref other => panic!("unexpected item kind: {other:?}"),
        };
        assert!(d.set_pattern(pat, updated));
        (
            d,
            pat,
            "Shaft with Linear Pattern spacing 5 (chain_words General)",
            "The exact body was not taken (the exact kernel could not verify this shape), so the Chamfer is cut at its size in triangles on the exact body before it.",
            2i32,
        )
    };

    // 4. Leaning Loft (16x8 -> 30x15, h=40) + Fillet 2 bottom +Z + Chamfer 1.98 (CHAMFER_AS_BEFORE).
    let chamfer_as_before = {
        let mut d = solid_model::Document::new();
        let s0 = d
            .add_sketch_placed(solid_engine::Plane::Xz, [0., 0., 0.], [0.; 3])
            .unwrap();
        d.sketch_add(
            s0,
            solid_engine::Outline::Rect {
                center: [0.; 2],
                size: [16., 8.],
            },
        )
        .unwrap();
        let s1 = d
            .add_sketch_placed(solid_engine::Plane::Xz, [0., 40., 0.], [0.; 3])
            .unwrap();
        d.sketch_add(
            s1,
            solid_engine::Outline::Rect {
                center: [0.; 2],
                size: [30., 15.],
            },
        )
        .unwrap();
        let loft = d.loft(&[s0, s1]).unwrap();
        let f = d.fillet(loft, 2., vec![[0., 0., 4.]]).unwrap();
        let c = d.chamfer(f, 1.98, vec![[8., 0., 0.]]).unwrap();
        (
            d,
            c,
            "Leaning Loft + Fillet 2 + Chamfer 1.98 (CHAMFER_AS_BEFORE)",
            "The exact kernel cannot keep this Chamfer at its size along both faces, so it is built as before",
            4i32,
        )
    };

    // 5. Box + Chamfer 1 + Union with round-to-rect Loft (`chain_words(Explained, false)`).
    let chamfer_chain_explained = {
        let mut d = solid_model::Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(
            b,
            Shape::Box {
                width: 20.,
                height: 20.,
                depth: 20.,
            },
        );
        let c = d.chamfer(b, 1., vec![[0., 10., 10.]]).unwrap();
        let sa = d
            .add_sketch_placed(solid_engine::Plane::Xz, [0., 0., 0.], [0.; 3])
            .unwrap();
        d.sketch_add(
            sa,
            solid_engine::Outline::Circle {
                center: [0.; 2],
                radius: 6.,
            },
        )
        .unwrap();
        let sb = d
            .add_sketch_placed(solid_engine::Plane::Xz, [0., 25., 0.], [0.; 3])
            .unwrap();
        d.sketch_add(
            sb,
            solid_engine::Outline::Rect {
                center: [0.; 2],
                size: [10., 10.],
            },
        )
        .unwrap();
        let loft = d.loft(&[sa, sb]).unwrap();
        let u = d.combine(solid_model::CombineMode::Union, &[c, loft]).unwrap();
        (
            d,
            u,
            "Box + Chamfer 1 + round-to-rect Loft Union (chain_words Explained)",
            "The exact body was not taken (a loft between a round and a straight-sided section uses triangles), so the Chamfer is cut at its size in triangles on the exact body before it.",
            3i32,
        )
    };

    let mut failures = Vec::new();
    for (doc, id, name, want_substr, expected_extra_rows) in [
        shell_thicker,
        shell_just_over,
        shaft_at_5,
        chamfer_as_before,
        chamfer_chain_explained,
    ] {
        let solid = doc.tagged_solid_of(id).unwrap();
        let preview = MeshEngine::mesh_only().build(&solid);
        let settled = MeshEngine::new().build_within(&solid, budget);
        let settled_mesh = settled
            .as_ref()
            .unwrap_or_else(|e| panic!("{name}: settled build failed: {}", e.message));
        let reason = settled_mesh.approximation_reason().unwrap_or("");
        assert!(
            reason.contains(want_substr),
            "{name}: expected settled reason containing {want_substr:?}, got {reason:?}"
        );

        let doc_json = doc.to_json();
        for &win_w in &WINDOW_WIDTHS {
            let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
            app.s.doc = solid_model::Document::from_json(&doc_json).unwrap();
            app.s.set_input_rows(vec![id]);
            if let Ok(pm) = &preview {
                assert_eq!(app.s.accept_body(id, Ok(pm.clone())), None);
            }
            app.refresh_panels(&mut cx);
            // Simulate checking-exact preview state (as DisplayWorker shows before refinement finishes).
            app.ui.label(&cx, ids!(build_state)).set_text(
                &mut cx,
                "(checking exact geometry: the exact body is still being built)",
            );
            let mut target = UiCheckTarget::new(&mut cx);
            let body = app.ui.widget(&cx, ids!(body));
            for _ in 0..3 {
                target.draw(&mut cx, &body, dvec2(win_w, 1050.));
            }
            let (_, row_step) = measure_rows(&mut cx, &app, "build_state", 220., "A");
            let before_ph = rect_of(&cx, &app, "position_heading").pos.y;
            let before_ro_h = rect_of(&cx, &app, "readouts").size.y;

            // Settle with the real engine's final answer.
            assert_eq!(app.s.accept_body(id, Ok(settled_mesh.clone())), None);
            app.refresh_panels(&mut cx);
            target.draw(&mut cx, &body, dvec2(win_w, 1050.));
            let after_ph_f1 = rect_of(&cx, &app, "position_heading").pos.y;
            let after_ro_f1 = rect_of(&cx, &app, "readouts").size.y;
            for _ in 0..2 {
                target.draw(&mut cx, &body, dvec2(win_w, 1050.));
            }
            let after_ph_f3 = rect_of(&cx, &app, "position_heading").pos.y;
            let after_ro_f3 = rect_of(&cx, &app, "readouts").size.y;
            let bs_text = app.ui.label(&cx, ids!(build_state)).text();
            let bs_r = rect_of(&cx, &app, "build_state");
            let ro_r = rect_of(&cx, &app, "readouts");
            let ph_r = rect_of(&cx, &app, "position_heading");

            let ro_dy = after_ro_f3 - before_ro_h;
            let ph_dy = after_ph_f3 - before_ph;
            let above_dy = ph_dy - ro_dy;
            let rows_grew = (ro_dy / row_step).round() as i32;
            eprintln!(
                "[settle-real] {name} @ win={win_w}: readouts={ro_dy:+.1} px ({rows_grew:+} rows, expected {expected_extra_rows:+}), above={above_dy:+.1} px, total={ph_dy:+.1} px | bs={bs_text:?}"
            );
            if !bs_text.contains(want_substr) {
                failures.push(format!("{name} @ {win_w}: build_state missing {want_substr:?}: {bs_text:?}"));
            }
            if (after_ph_f1 - after_ph_f3).abs() > 0.01 || (after_ro_f1 - after_ro_f3).abs() > 0.01 {
                failures.push(format!(
                    "{name} @ {win_w}: frame 1 ({after_ph_f1:.1}, ro={after_ro_f1:.1}) != frame 3 ({after_ph_f3:.1}, ro={after_ro_f3:.1})"
                ));
            }
            if rows_grew != expected_extra_rows || (ro_dy - expected_extra_rows as f64 * row_step).abs() > 0.5 {
                failures.push(format!(
                    "{name} @ {win_w}: readouts grew by {ro_dy:+.1} px ({rows_grew} rows), expected +{expected_extra_rows} rows ({:+.1} px)",
                    expected_extra_rows as f64 * row_step
                ));
            }
            if ph_dy < -0.01 {
                failures.push(format!("{name} @ {win_w}: position_heading jumped UP by {ph_dy:+.1} px"));
            }
            if bs_r.pos.y + bs_r.size.y > ro_r.pos.y + ro_r.size.y + 0.5 {
                failures.push(format!("{name} @ {win_w}: build_state clipped by readouts ({bs_r:?} vs {ro_r:?})"));
            }
            if ph_r.pos.y < bs_r.pos.y + bs_r.size.y - 0.5 {
                failures.push(format!("{name} @ {win_w}: build_state overlaps position_heading ({bs_r:?} vs {ph_r:?})"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "real document settle failures:\n{}",
        failures.join("\n")
    );
}
