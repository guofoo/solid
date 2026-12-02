# The versioned demos live one directory below the repository root.
export SOLID_TEST_HANG_SECONDS
SOLID_TEST_HANG_SECONDS=$(cat "$(dirname "$0")/../tools/gate/hang-seconds")
demo_deadline() { echo $(( $(date +%s) + SOLID_TEST_HANG_SECONDS )); }
demo_waiting() { [ "$(date +%s)" -lt "$1" ]; }
