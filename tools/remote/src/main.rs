//! `solid-remote`: a thin binary over Makepad's remote client library (`makepad-remote`,
//! ARCHITECTURE section 3.4, "tools/remote"), for agents and scripts that drive a hidden Solid
//! instance started with `--remote`.
//!
//! ```text
//! solid-remote <pid|app-name|socket> <command> [k=v ...]
//! solid-remote 86800 status
//! solid-remote 86800 grab out=target/grab.png
//! solid-remote 86800 quit
//! ```
//!
//! The commands are the running application's own (`help` lists them; Makepad's remote guide
//! `docs/agents/app-remote.md` describes them); images are written by this client, never by the
//! application. Unlike Makepad's `makepad-remote` binary, this one has no server, tunnel, hub or
//! file-sync role: it only speaks to a local application endpoint, so nothing it does reaches the
//! network. Exit status: 0 when the answer had no error, 1 when it had one, 2 when the application
//! cannot be reached or the arguments are wrong.

#![forbid(unsafe_code)]

use std::io::Write;
use std::process::ExitCode;

const USAGE: &str = "usage: solid-remote <pid|app-name|socket> <command> [k=v ...]\n       solid-remote <pid> help     lists the application's commands\n";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut err = std::io::stderr();
    let Some((spec, rest)) = args.split_first() else {
        let _ = err.write_all(USAGE.as_bytes());
        return ExitCode::from(2);
    };
    if spec == "--help" || spec == "-h" {
        let _ = std::io::stdout().write_all(USAGE.as_bytes());
        return ExitCode::SUCCESS;
    }
    if spec.contains(':') && !spec.contains('/') {
        // `host:app` routes through Makepad's hub to another machine; Solid's tests and agents
        // drive local instances only (AGENTS.md rule 4: nothing leaves this machine).
        let _ = writeln!(
            err,
            "solid-remote: {spec}: only local applications (a pid, a name or a socket path)"
        );
        return ExitCode::from(2);
    }
    let client = match makepad_remote::Client::connect(spec) {
        Ok(c) => c,
        Err(e) => {
            let _ = writeln!(err, "solid-remote: {spec}: {e}");
            return ExitCode::from(2);
        }
    };
    if let Some(seconds) = std::env::var("SOLID_TEST_HANG_SECONDS").ok()
        .and_then(|value| value.parse::<u64>().ok()).filter(|s| *s > 0)
    {
        client.set_timeout(Some(std::time::Duration::from_secs(seconds)));
    }
    let argv = if rest.is_empty() {
        vec!["help".to_string()]
    } else {
        rest.to_vec()
    };
    let mut out = std::io::stdout();
    let result = makepad_remote::app::run(&client, &argv, &mut |line| {
        // A closed pipe (the reader went away) ends the output quietly.
        out.write_all(line.as_bytes()).is_ok() && out.write_all(b"\n").is_ok()
    });
    match result {
        Ok(false) => ExitCode::SUCCESS,
        Ok(true) => ExitCode::from(1),
        Err(e) => {
            let _ = writeln!(err, "solid-remote: {e}");
            ExitCode::from(2)
        }
    }
}
