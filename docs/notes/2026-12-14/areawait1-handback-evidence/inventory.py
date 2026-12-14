from early import *
def snap(w,name):
    u=capture(w,name,True)
    print(name,[x for x in u.splitlines() if re.search(r'constrained|Length| mm"|freedom|Point [0-9]|reference\)|closed outline|updating\.\.\.|Checking support',x)],flush=True)
    return u
def action(w,name):
    assert name not in ['Open','Save As','Export STL','Import STEP','Export STEP','Save']
    out=w.rc('ui','act','q=role=button name="'+name+'"','press','wait=0')
    assert 'handled:' in out,(name,out)
def probe(w):
    u=w.ui()
    action(w,next(n for n in rows(u) if n.startswith('Sketch 3')))
    action(w,'Edit Sketch')
    snap(w,'edit')
    for k,step in enumerate(sys.argv[3:]):
        if step=='ready':
            wait(w.ui,lambda u:'area 1200 mm2' in u,'area 1200')
        elif step.startswith('mouse'):
            _,a,x,y=step.split(',')
            w.rc('mouse','k='+a,'x='+x,'y='+y,'wait=1')
        elif step.startswith('field'):
            _,old,new=step.split(',')
            w.change(old,new)
        elif ',' in step:
            w.click(*map(int,step.split(',')))
        else: action(w,step.replace('_',' '))
        snap(w,str(k)+step)
    snap(w,'last')
if __name__=='__main__':
    src=json.loads((r/'parts/mixed.solid').read_text())
    s=src['items'][5]['sketch']
    s['constraints'].append(dict(id=7,number=2,type='length',curve=5,value=45.0))
    s['next_ids'][2]=8
    (r/'parts/marked.solid').write_text(json.dumps(src))
    exercise(sys.argv[1],sys.argv[2],probe)
