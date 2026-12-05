from design import *
def basepart():
    t='bushing-01';p=open_stage(t)
    with opened(p,t) as w:
        w.press('Sketch Right');line(w,[(6,0),(30,0),(30,6),(18,6),(18,24),(6,24)]);w.press('Finish Sketch')
        collect(w,'Sketch 1');toolaxis(w,'Revolve','Sketch 1','Vertical','Revolve 1');saved(w)
def groove():
    t='bushing-02';p=open_stage(t,'bushing-01')
    with opened(p,t) as w:
        v(w,'Revolve 1');w.key('Escape');w.press('Sketch Right')
        # Profile extends beyond the hub to avoid a coincident outer wall.
        w.press('Rectangle');point(w,15,12,(60,24,60),(0,12));point(w,23,16,(60,24,60),(0,12))
        print('RECT',w.status(),w.texts('outline','area'));w.press('Finish Sketch');collect(w,'Sketch 2')
        toolaxis(w,'Revolve Cut','Sketch 2','Vertical','Cut 1');saved(w)
def notch():
    t='bushing-03';p=open_stage(t,'bushing-02')
    with opened(p,t) as w:
        v(w,'Cut 1');primitive(w,'Box','Box 1',(20,12,70),(31,3,0));combine(w,'Cut','Cut 1','Box 1','Cut 2');saved(w);w.press('Top');w.press('Fit');snapframe(w,t)
def bolt():
    t='bushing-04';p=open_stage(t,'bushing-03')
    with opened(p,t) as w:
        v(w,'Cut 2');w.key('Escape');w.press('Top');w.press('Fit')
        point(w,-24,0,(51,24,60),(-4.5,0));print('FACE',w.status());w.press('Hole');expect_row(w,'Hole 1');row(w,'Hole 1')
        pfields(w);print(hs(w));enter(w,1,4);collect(w,'Hole 1');print('V bolt',v(w))
if __name__=='__main__':
    for step in sys.argv[1:]:globals()[step]()

