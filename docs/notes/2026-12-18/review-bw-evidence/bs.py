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

def make(label):
    d=data(GUIDE)
    parts=d['items']
    last=5
    def feature(number,feature,value):
        nonlocal last
        new=copy.deepcopy(parts[4]);del new['combine']
        new.update(id=number,name=feature,suppressed=False)
        new.update(value)
        parts.insert(-2,new)
        last=number
        d['next_id']=number+1
    if label in ['fillet','named','suppress','roll','both','double','cancel']:
        feature(8,'Fillet 1',{'fillet':{'source':5,'radius':200.,'edges':[[50,0,20]] if label=='named' else []}})
    if label in ('chamfer','double','both'):
        feature(last+1 if last==8 else 8,'Chamfer 1',{'chamfer':{'source':last,'size':200. if label!='both' else 1.,'edges':[]}})
    if label=='shell':
        feature(8,'Shell 1',{'shell':{'source':5,'thickness':200.,'open':{'point':[20,0,20],'normal':[0,0,1]}}})
    if label=='hole':
        feature(8,'Hole 1',{'hole':{'source':5,'diameter':3.,'depth':None,'at':{'point':[150,0,20],'normal':[0,0,1]}}})
    if label=='cut':
        feature(8,'Box 1',{'shape':{'type':'box','width':30.,'height':40.,'depth':20.}})
        parts[-3]['position']=[200,0,0];parts[-3].pop('suppressed')
        feature(9,'Cut 2',{'combine':{'mode':'cut','inputs':[5,8]}})
    for row in parts[-2]['sketch']['part_curves']:row[2]=last
    return d

def run_trial(prefix,action,form):
    d=make('fillet')
    with W(prefix+'-'+action+'-'+form,d) as w:
        w.settled_tree();w.row('Extrude 1');replace_field(w,'20','22')
        enter(w,'toolbar','Sketch 3')
        assert 'Checking support' in w.dump('first')
        if action=='escape':w.key('Escape')
        elif action=='finish':
            if w.inside():w.press('Finish Sketch')
            else:w.key('Escape')
        elif action=='select':w.row('Sketch 1')
        elif action=='control':pass
        elif action=='repeat':w.press('Edit Sketch')
        w.dump('intervening')
        w.settled_tree()
        if action not in ('control','repeat'):
            wait(w.bar,lambda s:'Fillet 1 failed' in s,'failure notification');w.dump('settled');assert not w.inside()
            if not w.inside():enter(w,'toolbar','Sketch 3')
        w.dump('second')
        outcome(w);w.dump('open')
        assert w.inside()
        if prefix.startswith('main'):
            wait(w.nodes,lambda a:all(n.get('name')!='Checking support edges' for n in a),'inside check cleared')
        w.grab('pose')
        cols=[x for x in w.buttons() if 'mm (reference)' in x]
        say('EXPECTED LINE',cols,readout(w))
        if form=='diam':w.press('Dimension')
        x=692 if any('45 mm' in x for x in cols) else 825
        click(w,x,519);w.dump('point')
        if form=='diam':
            click(w,644,412);w.dump('axis');click(w,395,645)
        else:
            click(w,822,586);w.dump('line');w.press('Release Reference')
        w.dump('edit')
        w.press('Finish Sketch')
        doc=w.save_doc()
        s=sketch_of(doc,'Sketch 3')
        w.row('Extrude 3');w.settled_tree()
        def vol():return [n.get('name') for n in w.nodes() if n['role']=='static_text' and 'volume' in (n.get('name') or '')]
        say('RETRY',w.run.name,doc['items'][1]['extrude'],s['points'][1],s.get('part_curves'),s['constraints'][-1],vol())
        w.dump('built');w.grab('built')
        assert any('100 mm (reference)' in v for v in cols)
        assert abs(s['points'][1]['at'][0]-22.5)<1e-6
        if form=='diam':assert s['constraints'][-1]['value']==75
        else:assert all(c[0]!=5 for c in s['part_curves'])
        assert any('volume 3600 mm3' in v for v in vol())
def saving(case):
    guide=case.startswith('guide')
    with W(case,GUIDE if guide else STAIR) as w:
        w.settled_tree()
        if guide:
            w.row('Extrude 1');replace_field(w,'20','22')
            w.key('KeyJ','k=down')
        request(w,'Sketch 3' if guide else 'Sketch 4')
        assert 'Checking support edges' in w.dump('start')
        w.rc('key','c=KeyS','logo=1','wait=0')
        w.rc('key','c=Escape','wait=1')
        b=w.dump('after')
        if guide:w.key('KeyJ','k=up')
        w.settled_tree()
        if not guide and not w.inside():wait(lambda:readout(w),lambda a:a and 'updating' not in a[0],'final sketch readout')
        wait(w.bar,lambda b:'Saving' not in b,'end of Save')
        last=w.dump('final');w.grab('final')
        say('SAVE',case,b,last,data(w.path)['items'][1]['extrude'])
        assert not w.inside() and last.endswith('Edit Sketch cancelled')
if __name__=='__main__':
  for case in sys.argv[1:]:
    try:
        if case.startswith('again'):run_trial(*case.split('-'))
        else:saving(case)
    except Exception:traceback.print_exc()
