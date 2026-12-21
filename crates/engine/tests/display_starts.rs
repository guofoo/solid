//! Every start has a reason to trust its final answers (N-654). List the function,
//! not just the file, so a second start in an existing test must be reviewed too.
use std::{fs, path::Path};

#[derive(Debug)]
enum Class {
    // Function that checks the final result before anyone uses it.
    Helper,
    // A worker kept across builds has a different function for taking its answers.
    Shared(&'static str),
    // Requires exactness or specific geometric refusal words downstream.
    Exact,
    // Exercises the worker protocol, checking final bodies in the test itself.
    Protocol,
}

use Class::*;
const STARTS: &[(&str, &str, Class)] = &[
    ("engine/tests/support/display.rs", "final_body", Helper),
    ("engine/tests/exact.rs", "a_display_job_publishes_its_preview_before_refining_after_quiet", Protocol),
    ("engine/tests/exact.rs", "opening_a_busy_window_cannot_finish_refinement_before_it_consumes_the_preview", Helper),
    ("engine/tests/exact.rs", "a_drag_can_pause_without_starting_exact_work_and_a_crossing_hole_never_reports_a_preview_error", Protocol),
    ("engine/tests/exact.rs", "an_unsupported_recipe_keeps_the_same_preview_allocation_when_it_becomes_final", Helper),
    ("engine/tests/names.rs", "editing_a_finish_size_reuses_its_resolved_edge_but_a_changed_input_waits", Exact),
    ("model/tests/approx1.rs", "new", Exact),
    ("model/tests/chamferend.rs", "builder", Helper),
    ("model/tests/exact_time.rs", "displayed", Exact),
    ("model/tests/holes_from_planes.rs", "up_to_next_does_not_nick_a_spherical_wall_behind_the_first", Exact),
    ("model/tests/lever_fillet.rs", "new", Shared("body")),
    ("model/tests/loft_grids.rs", "two_sections_on_every_pair_of_sketch_grids", Exact),
    ("model/tests/many_holes.rs", "final_body", Exact),
    ("model/tests/one_pose_lever.rs", "final_volume", Exact),
    ("model/tests/review_h_ring.rs", "final_answer", Exact),
    ("model/tests/seed_off.rs", "finals", Exact),
    ("model/tests/through_ends.rs", "a_cut_that_goes_through_ends_clear_of_the_part_at_every_size_part_outline_face_and_end", Exact),
    ("model/tests/through_ends.rs", "the_designers_box_and_the_cylinder_read_their_hand_figures", Exact),
    ("model/tests/up_to_next.rs", "final_build", Exact),
    ("model/tests/up_to_next.rs", "a_tool_grazing_a_spherical_second_wall_never_nicks_it", Exact),
    ("model/tests/volumes.rs", "lines_of", Helper),
];

fn walk(dir: &Path, visit: &mut impl FnMut(&Path)) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            walk(&path, visit);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            visit(&path);
        }
    }
}

#[test]
fn every_display_worker_start_is_classified() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut remaining: Vec<_> = STARTS.iter().collect();
    let mut errors = Vec::new();
    for dir in ["engine/tests", "model/tests"] {
        walk(&root.join(dir), &mut |path| {
            let file = path.strip_prefix(root).unwrap().to_str().unwrap();
            let text = fs::read_to_string(path).unwrap();
            let code = text
                .lines()
                .map(|line| line.split("//").next().unwrap())
                .collect::<Vec<_>>()
                .join("\n");
            let code = code.split_whitespace().collect::<Vec<_>>().join(" ");
            // Keep starts visible even when the constructor is split over lines.
            // Aliasing the type would hide it from this source check.
            if code.contains(concat!("DisplayWorker", " as "))
                || code
                    .split("type ")
                    .skip(1)
                    .any(|t| t.split(';').next().unwrap().contains("DisplayWorker"))
            {
                errors.push(format!(
                    "{file} aliases the worker. Use its full type name at the start"
                ));
            }
            let functions: Vec<_> = code
                .split("fn ")
                .map(|part| {
                    let name = part
                        .split(|c: char| !c.is_alphanumeric() && c != '_')
                        .next()
                        .unwrap();
                    (name, part.split_whitespace().collect::<String>())
                })
                .collect();
            for (name, body) in &functions {
                for _ in body.match_indices(concat!("DisplayWorker", "::new")) {
                    let Some(i) = remaining
                        .iter()
                        .position(|(f, n, _)| f == &file && n == name)
                    else {
                        errors.push(format!("{file}::{name} has an unclassified start"));
                        continue;
                    };
                    let check = match remaining.swap_remove(i).2 {
                        Helper => name,
                        Shared(method) => method,
                        Exact | Protocol => continue,
                    };
                    if !functions.iter().any(|(n, body)| {
                        *n == check && body.contains(concat!("answer", "::display("))
                    }) {
                        errors.push(format!(
                            "{file}::{check} must check the final reply with answer::display"
                        ));
                    }
                }
            }
        });
    }
    assert!(errors.is_empty() && remaining.is_empty(),
        "Classify each new start in display_starts.rs as Helper, Shared, Exact or Protocol.\n{}\nMissing starts: {remaining:?}", errors.join("\n"));
}
