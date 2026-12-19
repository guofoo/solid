from driver import *
import traceback,signal,copy
def stop(signum,frame):raise KeyboardInterrupt
signal.signal(signal.SIGTERM,stop)
ways=['toolbar','row','name','sketch','feature','points']
def data(which):
    return json.loads(which.read_bytes())
def hole(d,stock,id,sketch):
    s=d['items'][-2]['sketch']
    s['points'].append({'id':s['next_ids'][0],'at':[-9.,0.]})
    s['next_ids'][0]+=1
    h=next(i for i in data(STAIR)['items'] if 'hole' in i)
    h.update(id=id);h['hole'].update(sketch=sketch,diameter=3.,source=stock)
    d['items'][-1]=h
    return d
def menu(w,target,cmd):
    x,y=w.centre('button',target)
    w.mouse('move',x,y);w.mouse('click',x,y,'b=1')
    if cmd:
        x,y=w.centre('menu_item',cmd)
        w.mouse('move',x,y);w.mouse('click',x,y)
def enter(w,way,name,feat='Extrude 3'):
    if way=='toolbar':w.row(name);w.press('Edit Sketch')
    if way in ('row','name'):
        x,y=w.centre('button',name)
        if way=='row':x=30
        w.mouse('move',x,y);w.mouse('dblclick',x,y)
    if way in ('sketch','feature'):menu(w,name if way=='sketch' else feat,'Edit Sketch')
    if way=='points':w.row('Hole 1');w.press('Edit points')
def replace_field(w,old,new,finish=True):
    f=next(f for f in w.fields() if f[2]==old)
    w.rc('ui','type','node='+f[0],'t='+new,'from=0','to='+str(len(f[2])))
    back=next(x for x in w.fields() if x[0]==f[0])[2]
    say('READBACK',old,back);assert back==new
    if finish:w.key('ReturnKey')
def click(w,x,y,*a):
    w.mouse('move',x,y);w.mouse('click',x,y,*a)
def edit(w,name,way,step,kind,diam=False):
    b=w.dump(step+'-asked')
    if not w.inside() and 'Checking support' not in b:raise AssertionError(b)
    wait(w.inside,lambda x:x,'Finish Sketch')
    w.dump(step+'-open')
    say('POSE',readout(w),[x for x in w.buttons() if 'reference' in x.lower()])
    if way=='points':w.press('Pick')
    if diam:
        w.grab('before')
        w.press('Dimension')
        for i,(x,y) in enumerate([(825,519),(644,412),(395,645)]):
            click(w,x,y);w.dump('pick'+str(i))
    else:
        if kind=='guide':click(w,500,586)
        elif way=='points':w.row('Distance Point 1 to Line 1 = 15 mm')
        else:w.row('Point on: Point 5, Line 1')
        w.dump(step+'-picked')
        if 'Release Reference' not in w.buttons():
            w.grab('miss');raise AssertionError('no Release')
        w.press('Release Reference');w.dump(step+'-release')
    w.press('Finish Sketch')
    doc=w.save_doc()
    shutil.copyfile(w.path,w.run/(step+'-saved.solid'))
    s=sketch_of(doc,name)
    say('SAVED',w.run.name,step,s['points'][:2],s.get('part_curves'),[c for c in s['constraints'] if 'diameter' in c['type']],len(s['constraints']))
    feat='Extrude 3' if way!='points' else 'Hole 1'
    if kind=='guide':
        w.row(feat)
        def volume():
            return [n.get('name') for n in w.nodes() if n['role']=='static_text' and 'volume' in (n.get('name') or '')]
        if way!='points':wait(volume,lambda v:bool(v),'Extrude 3 volume')
        say('VOLUME',w.run.name,step,volume())
    return doc
def run(kind,way,tag):
    stair=kind=='stair'
    name='Sketch 4' if stair and way!='points' else 'Sketch 3'
    src=STAIR if stair else hole(data(GUIDE),5,7,6) if way=='points' else GUIDE
    with W(tag+'-'+kind+'-'+way,src) as w:
        w.settled_tree()
        for step in (['file','changed'] if stair else ['changed']):
            if step=='changed':
                if stair:w.press('Undo');w.settled_tree()
                w.row('Extrude 1');replace_field(w,*(['300','302'] if stair else ['20','22']))
            enter(w,way,name)
            edit(w,name,way,step,'stair' if stair else 'guide',kind=='diam')
if __name__=='__main__':
    for way in sys.argv[3:] or ways:
        try:run(sys.argv[2],way,sys.argv[1])
        except Exception:traceback.print_exc()
