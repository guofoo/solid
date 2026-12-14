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
    ('left','move,336,453 down,336,453 move,310,433 move,288,404 pic1 up,288,404'),
    ('tied','move,336,453 down,336,453 move,325,476 move,295,490 pic1 up,295,490'),
    ('picked','click,336,527 move,336,527 down,336,527 move,384,543 move,427,575 pic1 up,427,575'),
    ('axisline','Dimension click,618,505 click,650,674 pic1 click,705,673'),
    ('axisfinal','Dimension click,619,528 click,650,675 pic1 ready'),
    ('axischeck','ready Dimension click,791,528 click,650,675'),
]:
    try:exercise('try-'+name,'marked',inspect)
    except Exception:traceback.print_exc()
