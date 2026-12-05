"""Review R replay, step 1: R1 to R5 on the new head, on copies of the archived parts."""
import sys, json
from design import *
from skew import show
ARCH=Path('/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-r-work/parts')
def run(name,row):
    p=WORK/(name+'.solid'); shutil.copy(ARCH/(name+'.solid'),p)
    with opened(p,name) as w:
        w.settled(); val,about,st=show(w,row)
        print('WORDS',name,row,('about ' if about else '')+val,[b for b in w.buttons() if b.startswith(row)],'|',st,flush=True)
if __name__=='__main__':
    for a in sys.argv[1:]:
        n,r=a.split(':'); wrap(run,n,r)
