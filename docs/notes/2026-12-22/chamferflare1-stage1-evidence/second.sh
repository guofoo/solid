set -eu
P=$(dirname "$0")
FLARE_TRIAL=shared bash "$P/batch.sh" sharedTracked tracked
python3 "$P/paired.py"
if test -s "$P/replay"; then
 for trial in E T D; do
   FLARE_TRIAL=$trial bash "$P/batch.sh" ${trial}Replay replay
 done
fi
python3 "$P/paired.py" finish
