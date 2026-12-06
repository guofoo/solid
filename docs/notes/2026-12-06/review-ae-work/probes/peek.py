import sys
sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAE/probes')
from w import W
bindir, path, log = sys.argv[1:4]
w=W(bindir,path,log)
try:
    print('settle', w.settle())
    u=w.ui(); print(u)
finally:
    w.quit()
