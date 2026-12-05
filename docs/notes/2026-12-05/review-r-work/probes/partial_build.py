from meet import *
import math
def rowinfo(w):
    return [b for b in w.buttons() if re.match(r'Plate|Hole [0-9]|(Linear|Circular) Pattern [0-9]|Fillet [0-9]',b)]
def viewat(w,dx,dz):
    x,y,ww,hh=w.canvas()
    scale=hh*math.sin(min(math.atan(math.tan(math.radians(16))*ww/hh),math.radians(16)))/(1.08*math.tan(math.radians(16))*math.sqrt(40**2+20**2+30**2))
    w.click(round(x+ww/2+dx*scale),round(y+hh/2+dz*scale))
def investigate(w):
    print('ROWS',rowinfo(w),w.status());w.pressp('Linear Pattern 1');print('PATTERN',w.status(),w.texts('mm3','nothing','copy','cut'))
    if any(b.startswith('Fillet 1') for b in w.buttons()):
        w.pressp('Fillet 1');w.settled();print('FINISH',w.status(),w.texts('mm3','checking','failed','edge'));w.press('Edges')
        print('OPEN EDGES',w.status(),w.texts('lost','checking','did not','Click an edge'))
        if 'Cancel Edges' in w.buttons():
            w.until('end of Edges exact check',lambda: 'Checking its edges' not in (w.status() or ''));print('END EDGES',w.status(),w.texts('lost','edge','checking'))
            w.rc('grab',f'out={WORK}/partial-edges-final.png');w.press('Finish' if 'Finish' in w.buttons() else 'Cancel Edges');print('CLOSE EDGES',w.status())
    print('SAVE',names(w))
def run():
    t='partial-author';p=fixture(t,base()+[pattern()])
    with opened(p,t) as w:
        w.settled();w.pressp('Linear Pattern 1');print('BEFORE',w.exact(),rowinfo(w));w.press('Top');w.press('Fit');viewat(w,-20,4);print('CLICK',w.status())
        w.press('Fillet');print('PRESSED',w.status());w.until('fillet made or refused',lambda: any(b.startswith('Fillet 1') for b in w.buttons()) or any(k in (w.status() or '').lower() for k in ('failed','cannot','does not','too large','could not','did not','refused','wait for','pick an edge')))
        w.settled();investigate(w)
    with opened(p,t+'-reopen') as w:
        w.settled();investigate(w)
    t='partial-from-file';p=fixture(t,base()+[pattern(),item(4,'Fillet 1',fillet=dict(source=3,radius=1.,edges=[[20.,20.,0.]]))])
    with opened(p,t) as w:
        w.settled();investigate(w)
if __name__=='__main__':run()

