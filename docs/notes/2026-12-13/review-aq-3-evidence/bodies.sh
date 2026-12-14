set -eu
source "$(dirname "$0")/env"
(cd "$P";bash "$T/runner" volnew bodies)
(cd "$B";bash "$T/runner" volold bodies)
