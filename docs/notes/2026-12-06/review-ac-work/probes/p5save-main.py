import sys, shutil, subprocess, os, filecmp
sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAC/probes')
import w as wm; wm.HANG=300
from w import W
B=sys.argv[1]; srcs=sys.argv[2:]
print(f'# binary {B}/solid commit bc746045 (main-bin)', flush=True)
for src in srcs:
    name=src.replace('/Users/edwardtan/git/solid-new/.worktrees/fixhist/','').replace('/','__')
    p=f'{wm.S}/parts/save/{name}'; shutil.copy(src,p)
    w=W(B,p,f'{wm.S}/runs/save-{name}.log')
    seen=w.settle()
    try:
        w.save()
        same=filecmp.cmp(src,p,shallow=False)
        print(('SAME ' if same else 'DIFF ')+name, '| last status:', seen[-1] if seen else '', flush=True)
    except AssertionError as e:
        print('NOTSAVED', name, e, flush=True)
    w.quit()
    left=subprocess.run(['pgrep','-f',p],capture_output=True,text=True).stdout.strip()
    if left: print('STILL RUNNING', name, left)
