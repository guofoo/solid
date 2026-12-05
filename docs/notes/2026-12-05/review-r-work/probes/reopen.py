"""Review R: a saved part reopened and saved again keeps its bytes, its count and its volume."""
import sys
from design import *
from skew import show
def run(tag,rowname):
    src=WORK/(tag+'.solid'); p=WORK/(tag+'-reopen.solid'); shutil.copy(src,p); before=p.read_bytes()
    with opened(p,tag+'-reopen') as w:
        w.settled(); val,about,status=show(w,rowname); rows=[b for b in w.buttons() if b.startswith(rowname)]
        w.save()
    after=p.read_bytes()
    print('REOPEN',tag,'volume',('about ' if about else '')+val,'row',rows,'same bytes',before==after,len(before),len(after),'|',status,flush=True)
if __name__=='__main__':
    for a in sys.argv[1:]:
        t,r=a.split(':'); wrap(run,t,r)
