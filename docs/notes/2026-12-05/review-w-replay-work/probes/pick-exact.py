from pathlib import Path
import os,sys
r=Path(__file__).resolve().parents[1];old=r.parent;which=sys.argv[1]
src=(old/'probes/window.py').read_text().replace("root.parent/'gate/target/release/solid'","Path('/private/tmp/claude-501/s/283008210176/scratchpad/main-bin/solid')")
extra=(old/'probes/pick.py').read_text().split('extra="""')[1].split('"""')[0]
extra="""   if 'mm, volume ' not in finished: raise RuntimeError('final exact body unavailable: '+str([x for x in finished.splitlines() if 'approximate:' in x]))
"""+extra
src=src.replace("   if os.getenv('W_SAVE'):",extra+"   if os.getenv('W_SAVE'):")
for attempt in range(1,4):
 try:
  os.environ['W_SERIES']='-pick-exact-'+str(attempt);sys.argv=['window',which,str(old/'parts/ball-trim-pole.solid')]
  exec(compile(src,__file__,'exec'));break
 except RuntimeError as e:print('pick attempt',attempt,repr(e)[:290],flush=True)
