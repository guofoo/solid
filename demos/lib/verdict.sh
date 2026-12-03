# Whether a demo passed: the one place where that is decided (decision N-095), read by the
# wrapper of a bare run (demos/lib/gate.sh) and by the release check (tools/gate/demos.sh).
#
#   demo_verdict <name> <exit status> <file holding the demo's standard output>
#
# A demo passed only if it ended with status 0 AND the last line of its standard output is
# "PASS <name>", which only `demo_passed` prints, as the demo's last act. Neither is taken on
# its own: /bin/sh can end with 0 after a fatal error (a helper that cannot be sourced, no line),
# and a step can fail after output that looks like a pass (a line, a status that is not 0).
demo_verdict() {
    [ "$2" -eq 0 ] && [ "$(tail -n 1 "$3" 2>/dev/null)" = "PASS $1" ]
}
