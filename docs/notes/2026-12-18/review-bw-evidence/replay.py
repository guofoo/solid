from driver import *
import signal,traceback
def stop(signum,frame):
    raise KeyboardInterrupt
signal.signal(signal.SIGTERM,stop)
def record(w,label):
    b=w.dump(label)
    return b
def clicks(w,x,y,when):
    w.mouse('down',x,y,f'time={when}')
    w.mouse('up',x,y,f'time={when+0.05}')
def run(w,case):
    w.settled_tree()
    if case.startswith('double'):
        n=w.node('button','Sketch 4')
        x,y=w.centre('button','Sketch 4')
        if case=='doubleat1': y=round(n['bounds'][1])+1
        say('target',x,y)
        request(w)
        assert 'Checking support edges' in record(w,'requested')
        w.mouse('move',x,y)
        clicks(w,x,y,1000.)
        assert 'Checking support edges' in record(w,'first')
        wait(w.inside,lambda v:v,'Sketch 4 toolbar')
        record(w,'open')
        clicks(w,x,y,1000.2)
        outcome(w)
        b=record(w,'after')
        w.grab('after')
    elif case=='same':
        # A genuine native double click in the same mode.
        x,y=w.centre('button','Sketch 4')
        w.mouse('move',x,y)
        clicks(w,x,y,1000.)
        clicks(w,x,y,1000.2)
        b=record(w,'requested')
        assert 'Checking support edges' in b or w.inside()
        wait(w.inside,lambda v:v,'genuine double click')
        b=record(w,'after')
    elif case in ['field','focus','menu','delete','ready-menu','escape']:
        base=request(w)
        assert 'Checking support edges' in record(w,'request')
        if case in ('field','focus'):
            f=next(f for f in w.fields() if f[2]=='Sketch 4')
            if case=='field':
                w.rc('ui','type','node='+f[0],'t=Sketch 4b','from=0','to='+str(len(f[2])))
                assert next(v for i,p,v,s in w.fields() if i==f[0])=='Sketch 4b'
            else:
                target=next(n for n in w.nodes() if n['id']==f[0])
                x,y,a,h=target['bounds']
                w.mouse('click',round(x+a/2),round(y+h/2))
        elif case!='escape':
            x,y=w.centre('button','Sketch 4')
            w.mouse('move',x,y);w.mouse('click',x,y,'b=1')
            assert w.node('menu_item','Delete')
            if case=='delete':
                mx,my=w.centre('menu_item','Delete')
                w.mouse('move',mx,my);w.mouse('click',mx,my)
            elif case=='ready-menu':
                worker_done(w,base)
        record(w,'before')
        w.key('Escape'); b=record(w,'first')
        if case in ('field','focus'):assert next(v for i,p,v,s in w.fields() if i==f[0])=='Sketch 4'
        if case=='ready-menu':
            assert not w.node('menu_item','Delete')
            wait(w.inside,lambda v:v,'released menu opens Sketch 4')
            b=record(w,'after')
        else:
            if case!='escape':
                assert b.startswith('Checking support edges') and 'Edit Sketch cancelled' not in b
                w.key('Escape'); b=record(w,'second')
            assert b=='Edit Sketch cancelled'
            wait(lambda:readout(w),lambda v:v and 'updating' not in v[0],'final sketch readout')
            assert not w.inside()
    else:
        base=request(w)
        assert 'Checking support edges' in record(w,'request')
        w.press(case)
        b=record(w,'after')
        assert 'Checking' not in b and b.count('Edit Sketch cancelled. Another tool is active')==1
        worker_done(w,base)
        for _ in range(5):
            assert b==w.bar() and not w.inside()
        record(w,'quiet')
    vals=[f[2] for f in w.fields()]
    inside=w.inside()
    if case.startswith('double') or case in ('same','ready-menu'):
        assert 'Sketch 3' not in vals or not inside
        assert 'click a dimension to edit it' not in b
        assert (not inside or 'Sketch 4' in vals)
    doc=w.save_doc()
    saved=sketch_of(doc,'Sketch 4')
    original=json.loads(STAIR.read_bytes())
    say('SAVE',w.run.name,'source equals',original==doc,'same bytes',digest(w.path)==digest(STAIR),'point',saved['points'][0]['at'],'field',vals[:3],'mode',inside)
    assert original==doc
if __name__=='__main__':
    failures=[]
    for task in sys.argv[2:]:
        width,case=task.split('-',1)
        try:
            with W(sys.argv[1]+'-'+task,STAIR,width=int(width)) as w:run(w,case)
        except Exception:
            failures.append(task);traceback.print_exc()
    say('failed',failures)
    sys.exit(bool(failures))
