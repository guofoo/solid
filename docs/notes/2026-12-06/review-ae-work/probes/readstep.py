# open a COPY of a file hidden, settle, press each object row, print status and volume words
import sys, re, shutil, os
sys.path.insert(0,'/private/tmp/claude-501/s/283008210176/scratchpad/reviewAE/probes')
from w import W
bindir, src, tag = sys.argv[1:4]
S='/private/tmp/claude-501/s/283008210176/scratchpad/reviewAE/reads'
os.makedirs(S, exist_ok=True)
copy=f'{S}/{tag}-{os.path.basename(src)}'
shutil.copyfile(src, copy)
w=W(bindir,copy,copy+'.app.log')
try:
    seen=w.settle()
    print('STATUS', ' / '.join(seen))
    rows=re.findall(r'^    #[0-9a-f]+ button "([^"]*)"', w.ui(), re.M)
    if src.endswith('.solid'): rows=[r for r in rows if r.startswith('Part')] or rows[-1:]
    for r in rows:
        w.press(r); w.settle(20)
        u=w.ui()
        vols=re.findall(r'static_text "([^"]*(?:volume|mm3|mm³|approximate|exact)[^"]*)"', u)
        print('ROW', r, '|', ' || '.join(vols))
finally:
    w.quit()
