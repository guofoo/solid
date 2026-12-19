#!/bin/bash
set -e
python3 "$SECOND/window.py" h:m:BShell@{11,12,13,14,15,16,17,18} h:a:BShell h:{m,a}:{box,flat}-0.01-shell-{2,3}-0.1 h:{a,m}:{flat-0.05-big,round-2-second,round-1-filcirc,round-1-lin40,Sliver}@again
python3 "$SECOND/pick.py" h 1 a
python3 "$SECOND/pick.py" h 2 m
