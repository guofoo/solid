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
def check(w):
    inspect(w)
    action(w,'Finish Sketch')
    w.row('Extrude 3')
    wait(w.ui,lambda u:settled(u) and re.search(r'volume [0-9.]+ mm3',u),'Extrude 3 volume after Release')
    snap(w,'built')
    w.row('Sketch 3')
    snap(w,'selected')
for name,steps in [('before','click,822,615 pic1 Release_Reference'),('after','ready click,822,615 pic1 Release_Reference')]:
    exercise('release-'+name,'marked',check)
