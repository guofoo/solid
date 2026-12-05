"""Open a copy of an exported STEP file in the hidden window and read the imported body's volume."""
import sys
from design import *
from skew import show
def run(t):
    src=WORK/(t+'.step'); p=WORK/(t+'-read.step'); shutil.copy(src,p)
    with opened(p,t+'-read') as w:
        w.until('STEP body available',lambda:'Imported 1 body' in (w.status() or ''))
        row=w.buttons()[-1]; val,about,st=show(w,row)
        print('STEPVOL',t,('about ' if about else '')+val,'|',st,flush=True)
if __name__=='__main__':
    for t in sys.argv[1:]: wrap(run,t)
