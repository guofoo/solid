#[path = "../../crates/model/tests/support/temp_place.rs"]
mod temp_place;
use std::{fs, process::Command};

#[test]
fn release_samples_and_partial_exports_are_read_back_from_the_cli() {
    let place = crate::temp_place::TempPlace::new("step-cli"); let out = place.join("out");
    let run = Command::new("sh")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/../demos/v0.18.sh"))
        .arg(&out)
        .env("SOLID_DEMO_BINARY", env!("CARGO_BIN_EXE_solid"))
        .env_remove("SOLID_ENGINE")
        .output()
        .unwrap();
    // A demo passed only if it said so as its last line (N-095); the status alone is not enough.
    assert!(
        String::from_utf8_lossy(&run.stdout).lines().last() == Some("PASS v0.18"),
        "{}\n{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    fs::remove_dir_all(out).unwrap();
}

#[test]
fn a_late_encoding_error_never_publishes_an_earlier_solid() {
    use solid_model::{Document, ShapeKind};

    let dir = crate::temp_place::TempPlace::new("step-late-error");
    fs::create_dir_all(&dir).unwrap();
    let model = dir.join("two-boxes.solid");
    let mut doc = Document::new();
    doc.add(ShapeKind::Box);
    let distant = doc.add(ShapeKind::Box);
    doc.rename(distant, "Distant box");
    doc.set_position(distant, [1e20, 0., 0.]);
    doc.save(&model).unwrap();

    for previous in [None, Some(b"previous STEP".as_slice())] {
        let target = dir.join("two-boxes.step");
        if let Some(bytes) = previous {
            fs::write(&target, bytes).unwrap();
        }
        let result = Command::new(env!("CARGO_BIN_EXE_solid"))
            .arg("--export-step")
            .arg(&target)
            .arg(&model)
            .env_remove("SOLID_ENGINE")
            .output()
            .unwrap();
        let reason = String::from_utf8_lossy(&result.stderr);
        assert!(
            !result.status.success()
                && reason.contains("Distant box")
                && reason.contains("nearer the origin"),
            "{reason}"
        );
        match previous {
            Some(bytes) => assert_eq!(fs::read(&target).unwrap(), bytes),
            None => assert!(!target.exists()),
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
#[test]
fn step_writes_the_link_target_atomically_and_protects_older_files_and_documents() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let dir = crate::temp_place::TempPlace::new("step-output");
    fs::create_dir_all(&dir).unwrap();
    let model = dir.join("source.solid");
    fs::copy(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../samples/handle-and-funnel.solid"
        ),
        &model,
    )
    .unwrap();
    let target = dir.join("private.step");
    let link = dir.join("link.step");
    let run = |output: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_solid"))
            .arg("--export-step")
            .arg(output)
            .arg(&model)
            .env_remove("SOLID_ENGINE")
            .output()
            .unwrap()
    };
    fs::write(&target, b"previous").unwrap();
    symlink("private.step", &link).unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o444)).unwrap();
    let refused = run(&link);
    assert!(
        !refused.status.success() && String::from_utf8_lossy(&refused.stderr).contains("read-only")
    );
    assert_eq!(fs::read(&target).unwrap(), b"previous");
    fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).unwrap();
    assert!(run(&link).status.success());
    assert_eq!(
        fs::read_link(&link).unwrap(),
        std::path::Path::new("private.step")
    );
    assert_eq!(
        fs::metadata(&target).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert!(fs::read(&target).unwrap().starts_with(b"ISO-10303-21;"));
    let alias = dir.join("alias.step");
    fs::hard_link(&model, &alias).unwrap();
    let original = fs::read(&model).unwrap();
    assert!(!run(&alias).status.success());
    assert_eq!(fs::read(&model).unwrap(), original);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_owners_coupon_is_one_closed_solid_with_all_six_surface_kinds() {
    let dir = crate::temp_place::TempPlace::new("step-coupon");
    fs::create_dir_all(&dir).unwrap();
    let step = dir.join("coupon.step");
    let log = dir.join("measure.log");
    let cli = Command::new(env!("CARGO_BIN_EXE_solid"))
        .arg("--export-step")
        .arg(&step)
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/data/exchange-coupon.solid"
        ))
        .env_remove("SOLID_ENGINE")
        .env("SOLID_ENGINE_TRACE", "1")
        .output()
        .unwrap();
    assert!(
        cli.status.success(),
        "{}",
        String::from_utf8_lossy(&cli.stderr)
    );
    assert!(String::from_utf8_lossy(&cli.stdout).contains("Exported 1 body to"));
    fs::write(&log, cli.stderr).unwrap();
    let text = fs::read_to_string(&step).unwrap();
    for kind in [
        "PLANE(",
        "CYLINDRICAL_SURFACE(",
        "CONICAL_SURFACE(",
        "SPHERICAL_SURFACE(",
        "TOROIDAL_SURFACE(",
        "RATIONAL_B_SPLINE_SURFACE(",
    ] {
        assert!(text.contains(kind), "missing {kind}");
    }
    let read = Command::new("python3")
        .args([
            "-B",
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../crates/engine/tests/step_readback/check.py"
            ),
        ])
        .arg(&step)
        .arg("--trace")
        .arg(&log)
        // A part with no name of its own is named after its document, not its last feature.
        .args(["--name", "exchange-coupon", "--product", "exchange-coupon"])
        .output()
        .unwrap();
    assert!(
        read.status.success(),
        "{}",
        String::from_utf8_lossy(&read.stderr)
    );
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
#[test]
fn both_cli_formats_preserve_a_new_destination_during_encoding() {
    use std::{io::Write, process::Stdio};
    let dir = crate::temp_place::TempPlace::new("cli-destination");
    let input = dir.join("input.solid");
    assert!(Command::new("mkfifo").arg(&input).status().unwrap().success());
    let mut doc = solid_model::Document::new();
    doc.add(solid_model::ShapeKind::Box);
    for format in ["stl", "step"] {
        let output = dir.join(format!("part.{format}"));
        fs::write(&output, b"first file").unwrap();
        let export = Command::new(env!("CARGO_BIN_EXE_solid")).arg(format!("--export-{format}"))
            .arg(&output).arg(&input).stderr(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        // Opening the writer rendezvous with the CLI after its destination check.
        let mut writer = fs::OpenOptions::new().write(true).open(&input).unwrap();
        fs::write(&output, b"another person's work").unwrap();
        writer.write_all(doc.to_json().as_bytes()).unwrap();
        drop(writer);
        let result = export.wait_with_output().unwrap();
        assert!(!result.status.success(), "{format} replaced a file that changed after the first check");
        assert!(String::from_utf8_lossy(&result.stderr).contains("changed on disk"));
        assert_eq!(fs::read(output).unwrap(), b"another person's work");
    }
    fs::remove_dir_all(dir).unwrap();
}
