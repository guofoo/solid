from inventory import *
def inspect(w):
    action(w,next(n for n in rows(w.ui()) if n.startswith('Sketch 3')))
    action(w,'Edit Sketch')
    for step in steps.split():
        if step=='ready':
            wait(w.ui,lambda u:'area 1200 mm2' in u,'area 1200')
        elif step.startswith('pic'):
            snap(w,step)
        elif ',' in step:
            a,x,y=step.split(',')
            w.rc('mouse','k='+a,'x='+x,'y='+y,'wait=1')
        else: action(w,step.replace('_',' '))
    snap(w,'last')
for name,steps in [
    ('point','click,619,528 pic1 ready pic2 click,791,528'),
    ('drag','move,619,528 down,619,528 move,637,540 move,700,561 pic1 up,700,561'),
    ('tie','move,619,528 down,619,528 move,635,513 move,650,490 pic1 up,650,490'),
    ('axis','Dimension click,619,528 click,650,675 pic1 click,683,679'),
    ('copy','click,566,527 Sketch_Row Apply_Row'),
    ('trim','Trim click,566,527'),
    ('line','Line click,500,690 move,500,527 pic1 click,500,527'),
    ('dim','Dimension click,520,527 click,500,680'),
    ('release','click,822,615 Release_Reference'),
]:
    try:exercise('fast-'+name,'marked',inspect)
    except Exception:traceback.print_exc()
