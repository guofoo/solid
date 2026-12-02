#!/bin/sh
# Cargo runs test harnesses by their disambiguated artifact names. "cargo run"
# uses the public binary or example name. Children of a harness inherit its policy.
case "${1##*/}" in
    *-[0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f])
        export SOLID_TEST_HANG_SECONDS
        SOLID_TEST_HANG_SECONDS=$(cat "$(dirname "$0")/hang-seconds") ;;
esac
exec "$@"
