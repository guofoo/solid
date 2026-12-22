
## Runs and limits

Starts from `date`, Tue Dec 22 2026 PST. Times are wall seconds. Cargo used release, offline, four jobs and four test threads, one foreground run at a time. The first standalone trace lacked an explicit Makepad pool cap and may have exceeded four threads. I set both Makepad core limits to four for all subsequent probes and repeated the trace under the cap with byte-identical output. The two compile failures were missing dylib search paths and a missing Profile import in scratch programs, both corrected. The two “out” failures are deliberate assertions on the original measurements. Commands, times, logs, programs and tables are in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/shellcover1/`.

