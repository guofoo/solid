#!/bin/sh
set -u
cd "/private/tmp/claude-501/s/283008210176/scratchpad/codex/reviewT/replay2"
label=$1
bin=$2
while read -r file; do
 name="$label-${file%.solid}"
 sh probes/run-ui.sh "$bin" "more-parts/$file" "$name" inspect-window.py > "logs/$name.gui" 2>&1
 echo "$file $?"
done < more-parts/files

