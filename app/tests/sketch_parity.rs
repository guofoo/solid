//! The interactive scripts include sketches which are edited or undone before
//! Save. Compare those poses while the unchanged scripts actually create them.
#[path = "../../crates/model/tests/support/temp_place.rs"]
mod temp_place;
use std::{fs, path::PathBuf, process::Command};

// Fails unless the child ran exactly the one named test and it passed (review F, finding 11).
#[path = "../../crates/model/tests/support/child.rs"]
mod child;

#[test]
fn sample_sketches_agree_with_the_reference_solver() {
    const CHILD: &str = "SOLID_SAMPLE_SKETCH_CHILD";
    if std::env::var_os(CHILD).is_none() {
        child::run_test_in_child(
            "sample_sketches_agree_with_the_reference_solver",
            Command::new(std::env::current_exe().unwrap())
                .env(CHILD, "1")
                .env("SOLID_SKETCH_COMPARE", "1")
                .env_remove("SOLID_SKETCH_REFERENCE"),
        );
        return;
    }
    let mut poses = 0;
    for entry in fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../samples")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "solid") {
            continue;
        }
        let doc = solid_model::Document::from_json(&fs::read_to_string(path).unwrap()).unwrap();
        for item in doc.items() {
            if let Some(mut g) = doc.sketch_geometry(item.id) {
                g.solve_in_place(None).unwrap();
                g.inspect(None).unwrap();
                doc.sketch_state(item.id)
                    .expect("inspection of the authored pose and support givens");
                poses += 1;
            }
        }
    }
    assert!(poses > 0);
}

/// The probe of review F, finding 11, kept: a child that is asked for a test this binary does
/// not have runs nothing and ends with success, and the check above must call that a failure.
#[test]
fn the_child_check_fails_when_the_child_runs_nothing() {
    let ran = std::panic::catch_unwind(|| {
        child::run_test_in_child("a_test_that_was_renamed", &mut Command::new(std::env::current_exe().unwrap()))
    });
    assert!(ran.is_err(), "a child that ran no test was taken for a pass");
}

#[test]
#[ignore = "replays every release demo on the hidden GPU window"]
fn demo_sketches_agree_with_the_reference_solver() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned();
    let output = std::env::var_os("SOLID_DEMO_CHECK_DIR");
    let place = crate::temp_place::TempPlace::new("demo-parity");
    let dir = output.as_ref().map(PathBuf::from).unwrap_or_else(|| {
        place.to_path_buf()
    });
    let mut demos: Vec<_> = fs::read_dir(root.join("demos"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "sh"))
        .collect();
    demos.sort();
    assert!(!demos.is_empty());
    let mut failed = Vec::new();
    let mut poses = 0;
    for demo in demos {
        let name = demo.file_stem().unwrap();
        let case = dir.join(name);
        fs::create_dir_all(&case).unwrap();
        let log = fs::File::create(case.join("result.log")).unwrap();
        let comparisons = case.join("poses.log");
        fs::write(&comparisons, "").unwrap();
        // Older tours use a shell process probe and a forced-exit fallback.
        // Keep every probe read-only and route shutdown to the owned app.
        let status = Command::new("sh")
            .args([
                "-c",
                r#"
            kill() {
                if [ "$1" = "-0" ]; then ps -p "$2" -o pid= > /dev/null
                else "$REMOTE" "$1" quit
                fi
            }
            . "$0"
        "#,
            ])
            .arg(&demo)
            .arg(&case)
            .current_dir(&root)
            .env("SOLID_SKETCH_COMPARISON_LOG", &comparisons)
            .env("MAKEPAD_HIDE_WINDOWS", "1")
            .env("SOLID_SKETCH_COMPARE", "1")
            .env_remove("SOLID_SKETCH_REFERENCE")
            .stderr(log.try_clone().unwrap())
            .stdout(log)
            .status()
            .unwrap();
        let records = fs::read_to_string(comparisons).unwrap();
        let count = records.lines().count();
        poses += count;
        println!(
            "{} {} ({count} comparisons)",
            name.to_string_lossy(),
            status
        );
        // Two workers can append their outcome text before either writes its newline.
        // A demo passed only if it said so as its last line (N-095).
        let said = fs::read_to_string(case.join("result.log")).unwrap();
        if said.lines().last() != Some(format!("PASS {}", name.to_string_lossy()).as_str()) || records.contains("mismatch") {
            failed.push(name.to_owned());
        }
    }
    assert!(
        poses > 0,
        "release app must run with sketch comparisons enabled"
    );
    assert!(
        failed.is_empty(),
        "{failed:?} failed. Logs in {}",
        dir.display()
    );
    if output.is_none() {
        fs::remove_dir_all(dir).unwrap();
    }
}
