export PREFIX=r4
/usr/bin/python3 -B -u "$R/replay.py" > "$R/replay.out" 2>&1
FOCUS='label fit field size 10 18' /usr/bin/python3 -B -u "$R/canvas3.py" '-3' 'a3' abc > "$R/canvas.out" 2>&1
/usr/bin/python3 -B -u "$R/branch3.py" > "$R/branch.out" 2>&1
/usr/bin/sed -e "s/'r3',False/'r4',False/g" -e "s@second/mainSolid@third/mainSolid@" "$R/checkall.py" > "$R/checkall4.py"
/usr/bin/python3 -B -u "$R/checkall4.py" > "$R/all.out" 2>&1
/usr/bin/python3 -B -u "$R/cross.py" > "$R/cross.out" 2>&1
/usr/bin/python3 -B -u "$R/latent.py" blur ret save bigret bigtab > "$R/latent.out" 2>&1
/usr/bin/python3 -B -u "$R/switchlabel.py" clicksave single double > "$R/again.out" 2>&1
/usr/bin/python3 -B -u "$R/focus.py" focus before button none > "$R/focus.out" 2>&1
/usr/bin/python3 -B -u "$R/thirdread.py" draft retry > "$R/cases.out" 2>&1
/usr/bin/python3 -B -u "$R/extra2.py" precision precision > "$R/precision.out" 2>&1
/usr/bin/python3 -B -u "$R/probes3.py" drawing > "$R/drawing.out" 2>&1
/usr/bin/python3 -B -u "$R/more3.py" empty > "$R/empty.out" 2>&1
/usr/bin/grep -E 'Error|Traceback' "$R/"*.out | /usr/bin/head -12
