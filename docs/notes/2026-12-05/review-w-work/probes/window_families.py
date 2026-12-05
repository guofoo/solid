from pathlib import Path
import os,sys,subprocess,time
o=Path(__file__).resolve().parents[1]
families='cone-apex-bore cone-cross-2.2 conical-tool-cross sphere-revolved-bore torus-arcs-bore breakout grazing tangent cross-block fillet-axial-bore round-rim-fillet round-rim-chamfer two-radii-chain trihedral-ball-patch shelled-fillet draft-pocket rib quarter-thin quarter-1mm circle-square-loft circle-square-loft-hole import-export-ball import-export-cross import-export-frustum mirror-round pattern-round conical-tool cone-bore ball-bore torus-bore primitive-torus-bore fillet-with-bore cone-cross-0'.split()
# The owner's review ends at about 03:34; admit fresh supplemental windows only until 03:31.
for n in families:
 if time.strftime('%H:%M')>='03:31':break
 fp=o/'parts'/(n+'.solid')
 if (o/'windows/head'/(n+'.ui')).exists():continue
 r=subprocess.run([sys.executable,o/'probes/window.py','head',fp])
 if r.returncode!=0:print('WINDOW FAILED',n,r.returncode,flush=True)
