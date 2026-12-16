export PREFIX=r5
/usr/bin/python3 -B -u "$R/replay.py" > "$R/replay.out" 2>&1
/usr/bin/python3 -B -u "$R/branch3.py" > "$R/branch.out" 2>&1
/usr/bin/python3 -B -u "$R/cross.py" > "$R/cross.out" 2>&1
/usr/bin/python3 -B -u "$R/latent.py" blur ret save bigret bigtab > "$R/latent.out" 2>&1
/usr/bin/python3 -B -u "$R/switchlabel.py" clicksave single double > "$R/again.out" 2>&1
/usr/bin/python3 -B -u "$R/focus.py" focus before button none > "$R/focus.out" 2>&1
/usr/bin/python3 -B -u "$R/thirdread.py" draft retry > "$R/cases.out" 2>&1
/usr/bin/python3 -B -u "$R/extra2.py" precision precision > "$R/precision.out" 2>&1
/usr/bin/python3 -B -u "$R/probes3.py" drawing > "$R/drawing.out" 2>&1
/usr/bin/python3 -B -u "$R/more3.py" empty > "$R/empty.out" 2>&1
