import sys, shutil, subprocess
sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAC/probes')
import w as wm; wm.HANG=300
from w import W
B=sys.argv[1]; tag=sys.argv[2]; src=sys.argv[3]; name=sys.argv[4]
p=f'{wm.S}/parts/{name}-{tag}.solid'; shutil.copy(src,p)
log=f'{wm.S}/runs/{name}-{tag}.log'
commit=open(B+'/COMMIT').read().strip() if __import__('os').path.exists(B+'/COMMIT') else '?'
print(f'# binary {B}/solid commit {commit}', flush=True)
w=W(B,p,log); print(w.settle())
print('VOL', w.volume())
import re
print('STATUS', w.status())
open(f'{wm.S}/runs/{name}-{tag}.ui','w').write(w.ui())
w.quit()
print('gone', subprocess.run(['pgrep','-f',p],capture_output=True,text=True).stdout.strip() or 'yes')
