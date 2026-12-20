set -e
git status --short
cd "$M"
bash "$D/replay.sh" main
bash "$D/side.sh" main
bash "$D/restore.sh"
