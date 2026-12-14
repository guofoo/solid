from inventory import *
import ui
name=sys.argv[1]
if name.startswith('tag'):ui.b=Path.cwd().parent/'keep/main-bin-v0.34.4'
if name.startswith('base'):ui.b=r/'base'
def show(w,label):
    u=capture(w,label,True)
    print(label,status(u),[x for x in u.splitlines() if re.search(r'constrained|Length| mm"|freedom|Point [0-9]|reference\)|closed outline|updating\.\.\.|Checking support|volume |centre \(|Mass ',x)],flush=True)
    return u
def built(w,part='Extrude 3'):
    w.row(part)
    wait(w.ui,lambda u:settled(u) and re.search(r'mm, volume [0-9.]+ mm3',u),part+' volume after Release')
    show(w,'built')
def check(w):
    action(w,next(n for n in rows(w.ui()) if n.startswith('Sketch 3')))
    action(w,'Edit Sketch')
    if 'early' not in name:wait(w.ui,lambda u:'area 1200 mm2' in u,'area 1200')
    w.rc('mouse','k=click','x=822','y=615','wait=1')
    show(w,'select')
    action(w,'Release Reference')
    show(w,'release')
    action(w,'Finish Sketch')
    built(w)
    w.row('Sketch 3')
    show(w,'sketch')
def manual(w):
    for i,step in enumerate(sys.argv[3:]):
        if step.startswith('field,'):w.change(*step.split(',')[1:])
        elif step.startswith('key,'):w.key(step[4:])
        elif step.startswith('wait,'):wait(w.ui,lambda u:step[5:] in u,step[5:])
        elif step.startswith('size,'):
            node=re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?',w.ui())
            assert 'handled:' in w.rc('ui','type','node='+node[1],'t='+step[5:],'from=0','to='+str(len(node[2] or '')))
            w.key('ReturnKey')
        elif ',' in step:
            x,y,*shift=step.split(',')
            for a in ['move','click']:w.rc('mouse','k='+a,'x='+x,'y='+y,'shift='+str(int(bool(shift))),'wait=1')
        elif step=='ui':pass
        elif step=='settle':w.settle()
        elif step=='built':built(w,'Extrude 1')
        elif step.startswith('row-'):w.row(step[4:])
        else:w.press(step)
        show(w,str(i)+step)
if sys.argv[2]=='blank':
    folder=r/'windows'/name
    folder.mkdir(parents=True)
    path=folder/'new.solid'
    assert not path.exists()
    w=W(path,folder)
    try:
        w.ready()
        manual(w)
    finally:w.quit()
else:exercise(name,sys.argv[2],manual if sys.argv[3:] else check)
