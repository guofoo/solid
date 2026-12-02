/// Runs the test `name` of this test binary in a child process set up by `command` (its
/// program, environment and any extra arguments), and fails unless the child ran exactly that
/// one test and it passed. A test that was moved or renamed would otherwise run nothing in the
/// child, which ends with success.
#[allow(dead_code)]
pub fn run_test_in_child(name: &str, command: &mut std::process::Command) -> std::process::Output {
    let output = command.arg("--exact").arg(name).output().unwrap();
    let out = String::from_utf8_lossy(&output.stdout);
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && out.contains("running 1 test") && out.contains("test result: ok. 1 passed"),
        "the child process did not run {name} alone and pass ({}):\n{out}\n{err}",
        output.status,
    );
    output
}
