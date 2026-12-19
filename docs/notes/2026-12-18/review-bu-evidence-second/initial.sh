#!/bin/bash
set -e
python3 "$SECOND/window.py" h:m:BShell@{1,2,3,4,5,6,7,8} h:a:BShell h:{m,a}:{box,flat}-0.01-shell-{2,3}-0.1 h:{a,m}:{flat-0.05-big,round-2-second,round-1-filcirc,round-1-lin40,Sliver}
python3 "$SECOND/pick.py" h 1 a
python3 "$SECOND/pick.py" h 2 m
