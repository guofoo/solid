from inventory import *
def make(name,count):
    doc=json.loads((r/'parts/marked.solid').read_text())
    s=doc['items'][5]['sketch']
    for i in range(count):
        a,c,_=s['next_ids']
        x=-15.-i*.5
        s['points'] += [dict(id=a,at=[x,-28.]),dict(id=a+1,at=[x,28.])]
        s['curves'].append(dict(id=c,number=c,type='line',a=a,b=a+1,construction=True))
        s['next_ids'][:2]=[a+2,c+1]
    (r/'parts'/(name+'.solid')).write_text(json.dumps(doc))
make('guide',1)
make('large',58)
def start(w):
    action(w,next(n for n in rows(w.ui()) if n.startswith('Sketch 3')))
    action(w,'Edit Sketch')
def click(w,x,y):return w.rc('mouse','k=click','x='+str(x),'y='+str(y),'wait=1')
def ready(w):
    wait(w.ui,lambda u:'area 1200 mm2' in u,'area 1200')
def check(w):
    start(w)
    if solved:ready(w)
    click(w,822,615)
    snap(w,'select')
    action(w,'Release Reference')
    snap(w,'release')
    action(w,'Finish Sketch')
    w.row('Extrude 3')
    wait(w.ui,lambda u:settled(u) and re.search(r'volume [0-9.]+ mm3',u),'Extrude 3 volume after Release')
    snap(w,'built')
    samples=[]
    for k in range(32):
        samples.append(re.findall('volume ([0-9.]+) mm3',capture(w,'vol%02d'%k)))
    print('volumes',samples,flush=True)
    w.row('Sketch 3')
    snap(w,'sketch')
    w.row('Extrude 3')
    snap(w,'back')
def guide(w):
    start(w)
    if solved:ready(w)
    action(w,'Dimension')
    click(w,783 if solved else 620,525)
    click(w,561,580)
    snap(w,'cue')
    click(w,479,680)
    snap(w,'result')
def large(w):
    start(w)
    action(w,'Length 1 = 12 mm')
    snap(w,'size')
    w.change('12','14')
    snap(w,'read')
    wait(w.ui,lambda u:'14 mm' in u,'updated dimension')
    snap(w,'done')
solved=True
for part in ['marked','mixed']:
    exercise(sys.argv[1]+'-'+part,part,check)
if sys.argv[1]=='head':
    for solved in (False,True):
        exercise('centre'+str(solved),'guide',guide)
