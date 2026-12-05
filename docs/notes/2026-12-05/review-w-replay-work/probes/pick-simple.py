from pathlib import Path
import os,sys
r=Path(__file__).resolve().parents[1];script=(r/'probes/face-window.py').read_text()
# Use the same known screen hit on the simple untrimmed sphere.
script=script.replace("exec(compile(s,__file__,'exec'))","s=s.replace('ball-trim-pole.solid','replay-ball.solid').replace(\"'-pick'\",\"'-pick-control'\");exec(compile(s,__file__,'exec'))")
exec(compile(script,__file__,'exec'))
