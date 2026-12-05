"""Review R: the words a failed Hole row says when it is selected after the part has settled."""
import sys
from design import *
def run(tag,rowname,suffix):
    src=WORK/(tag+'.solid'); p=WORK/(tag+'-words-'+suffix+'.solid'); shutil.copy(src,p)
    with opened(p,tag+'-words-'+suffix) as w:
        w.settled(); w.pressp('Block' if 'Block' in w.ui() else 'Plate'); w.settled(); w.pressp(rowname)
        w.until('status after selection', lambda: (w.status() or '').strip() != '' and 'checking' not in w.ui())
        print('WORDS',suffix,tag,'|',w.status(),'|',[b for b in w.buttons() if b.startswith(rowname)],'|',w.texts('holes cut','failed','copies')[:3],flush=True)
if __name__=='__main__':
    suffix=sys.argv[1]
    for a in sys.argv[2:]:
        t,r=a.split(':'); wrap(run,t,r,suffix)
