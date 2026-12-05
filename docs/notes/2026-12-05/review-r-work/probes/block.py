from design import *
def drill(w,view,uv,bounds,center,feature,diam,depth='Through All'):
    # Select first so this command makes one Hole and closes.
    w.key('Escape');w.press(view);w.press('Fit');point(w,*uv,bounds,center);print('PICK FACE',w.status())
    w.press('Hole');print('HOLE',w.status());expect_row(w,feature);row(w,feature);pfields(w)
    enter(w,1,diam)
    if depth!='Through All':enter(w,2,depth)
    j=collect(w,feature);v(w,feature);return j
def bores():
    t='block-01';p=open_stage(t)
    with opened(p,t) as w:
        primitive(w,'Box','Box 1',(80,40,60),(0,20,0));drill(w,'Right',(0,20),(80,40,60),(0,20),'Hole 1',10)
        drill(w,'Front',(0,20),(80,40,60),(0,20),'Hole 2',10);saved(w)
def pocket():
    t='block-02';p=open_stage(t,'block-01')
    with opened(p,t) as w:
        v(w,'Hole 2')
        primitive(w,'Box','Box 2',(10,20,10),(6,39,15));combine(w,'Cut','Hole 2','Box 2','Cut 1');saved(w)
def holes():
    t='block';p=open_stage(t,'block-02')
    with opened(p,t) as w:
        v(w,'Cut 1');drill(w,'Top',(-30,-15),(80,40,60),(0,0),'Hole 3',4,8)
        w.key('Escape');w.press('Linear Pattern');row(w,'Hole 3');pfields(w);typ(w,0,'18');typ(w,1,'4');w.press('Apply');print('APPLY',w.status());expect_row(w,'Linear Pattern 1')
        v(w,'Linear Pattern 1');print('COUNT',w.pressp('Linear Pattern 1'),w.texts('copies','nothing','lands'));w.press('Top');w.press('Fit');snapframe(w,'block-top');saved(w)
if __name__=='__main__':
    for a in sys.argv[1:]:globals()[a]()

