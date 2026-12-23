set -eu
P=$(dirname "$0")
cp "$P/cases" "$P/mainCases"
cp "$P/stressCases" "$P/cases"
for trial in base wide; do
 FLARE_TRIAL=$trial bash "$P/batch.sh" stress$trial table
done
cp "$P/mainCases" "$P/cases"
