set -eu
P=$(dirname "$0")
python3 "$P/traceRoutes.py"
python3 "$P/links.py"
git diff -- crates/engine > "$P/link-instrument.diff"
for trial in base skip legacy; do
 FLARE_TRIAL=$trial bash "$P/batch.sh" links$trial detail
done
FLARE_TRIAL=wide bash "$P/batch.sh" wide table
git apply -R "$P/link-instrument.diff"
