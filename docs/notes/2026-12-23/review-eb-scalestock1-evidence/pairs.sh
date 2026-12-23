#!/bin/bash
set -e
for src in base trial; do
  if [[ "$src" = base ]];then dst=trial;else dst=base;fi
  MODE=save SRC=$src bash "$S/probe.sh" "$src" saved "-save$1"
  MODE=open SRC=$src bash "$S/probe.sh" "$dst" saved "-open$1"
  (ulimit -t 10; python3 "$S/check.py" "$src-saved-save$1" "$dst-saved-open$1" 7)
done
