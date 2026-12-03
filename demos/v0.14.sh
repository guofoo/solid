#!/bin/sh
# Each feature is picked on the hidden window. Check the final measurements independently of
# the picture: rounding a long edge removes a different volume than rounding the short one.
set -eu
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.14.XXXXXX")}
mkdir -p "$out"
SOLID_LOCK_DIR=$(mktemp -d "$(cd "$out" && pwd)/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
python3 - "$root" "$out" <<'PY'
import contextlib, json, math, os, re, subprocess, sys, time
from pathlib import Path

HANG_SECONDS = int(os.environ["SOLID_TEST_HANG_SECONDS"])

root, out = (Path(p).resolve() for p in sys.argv[1:])
app, remote = (root/'target/release'/p for p in ('solid','solid-remote'))

def item(i, name, **payload):
    return dict(id=i,name=name,position=[0,0,0],rotation=[0,0,0],color=[138,160,186],visible=True,**payload)

def write(name, items, version=3):
    file=out/(name+'.solid')
    file.write_text(json.dumps(dict(format='solid-document',version=version,units='mm',
                                    next_id=max(i['id'] for i in items)+1,items=items)))
    return file

def wait(read, condition, what):
    end=time.monotonic() + HANG_SECONDS
    while time.monotonic()<end:
        value=read()
        if condition(value): return value
        time.sleep(.08)
    raise AssertionError(f'{what}: {str(value)[-1600:]}')

class Window:
    def rc(self,*args):
        return subprocess.run([remote,str(self.proc.pid),*args],capture_output=True,text=True,timeout=HANG_SECONDS).stdout
    def ui(self): return self.rc('ui')
    def press(self,name):
        reply=self.rc('ui','act',f'q=role=button name="{name}"','press','wait=1')
        assert 'handled:' in reply,(name,reply)
    def select(self,name):
        wait(self.ui,lambda tree:f'button "{name}"' in tree,name)
        self.press(name)
    def measure(self,name,volume):
        self.select(name)
        def measures(tree):
            match=re.search(r'(?:volume|about) ([\d.]+) mm3',tree)
            return match and 'checking exact geometry' not in tree and abs(float(match[1])-volume)<.001
        tree=wait(self.ui,measures,f'{name} volume {volume:.3f}')
        return re.search(r'area ([\d.]+) mm2, centre \(([^)]+)\)',tree).groups()
    def field(self,n,value):
        node=self.rc('ui','find','role=text_field',f'nth={n}')
        m=re.search(r'#([0-9a-f]+) text_field ="([^"]*)"',node)
        assert m,node
        assert 'handled:' in self.rc('ui','type',f'node={m[1]}',f't={value}','from=0',f'to={len(m[2])}')
        self.rc('key','c=ReturnKey','wait=1')
    def pick(self,dimensions,point,tool,body):
        self.press('Select')
        self.press('Top')
        self.rc('key','c=KeyF','wait=1')
        self.click_on_top(dimensions,point)
        wanted='face' if tool=='Hole' else 'edge'
        tree=self.ui()
        assert f'Picked: 1 {wanted}' in tree,(body,point,[s for s in tree.splitlines() if 'Picked' in s or ',789' in s])
        self.press(tool)
        self.select(tool+' 1')
    def click_on_top(self,dimensions,point,sketch=False):
        canvas=self.rc('ui','find','role=canvas')
        m=re.search(r'(\d+),(\d+) (\d+)x(\d+)',canvas)
        assert m,canvas
        x,y,w,h=map(float,m.groups())
        # Top view after Fit. The point is relative to the centre of the current bounds.
        t=math.tan(math.radians(16))
        half=min(math.atan(t*w/h),math.radians(16))
        depth=1.08*math.hypot(*dimensions)/2/math.sin(half)-(point[1] if sketch else 0)
        pixel=h/(2*t*depth)
        x,y=round(x+w/2+point[0]*pixel),round(y+h/2+point[2]*pixel)
        for event in ['move','click']: self.rc('mouse',f'k={event}',f'x={x}',f'y={y}','wait=1')
    def edit_outline(self,dimensions,point):
        self.select('Sketch 1'); self.press('Edit Sketch')
        self.click_on_top(dimensions,point,sketch=True)
        wait(self.ui,lambda t:'Selected Line' in t or 'Centre u' in t,'selected sketch outline')
    def frame(self,label):
        self.press('Iso')
        self.rc('key','c=KeyF','wait=1')
        self.rc('grab','out='+str(out/(label+'.png')))
        assert (out/(label+'.png')).stat().st_size>1000
    def save(self,file,version=13):
        self.press('Save')
        return wait(lambda:json.loads(file.read_text()),lambda d:d['version']==version and any('pick_names' in i for i in d['items']),'saved names')

@contextlib.contextmanager
def opened(file):
    win=Window()
    with (out/(file.stem+'.log')).open('a') as log:
        win.proc=subprocess.Popen([app,'--remote',file],env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1'),stdout=log,stderr=log)
        try:
            wait(win.ui,lambda t:'button "Select"' in t,'window')
            yield win
        finally:
            if win.proc.poll() is None:
                win.rc('quit')
                win.proc.wait(timeout=HANG_SECONDS)
            assert win.proc.poll() is not None

def box(): return item(1,'Plate',shape=dict(type='box',width=60,height=10,depth=40))
def removed(length): return (1-math.pi/4)*4*length

plate=write('plate',[box()])
with opened(plate) as w:
    w.measure('Plate',24000)
    w.pick((60,10,40),(30,5,0),'Fillet','Plate')
    w.measure('Fillet 1',24000-removed(40))
    w.select('Plate'); w.field(1,200)
    reading=w.measure('Fillet 1',80000-removed(40))
    assert float(reading[1].split(',')[0])<0
    data=w.save(plate)
    assert {f['role'] for f in data['items'][-1]['pick_names'][0]['faces']}=={'right','top'}
    w.frame('plate-200')
with opened(plate) as w: assert w.measure('Fillet 1',80000-removed(40))==reading
print('ok   short top edge after 60 to 200, save and reopen',flush=True)

legacy=data['items']
del legacy[-1]['pick_names']
with opened(write('legacy-points',legacy,10)) as w:
    w.select('Fillet 1 (failed)')
    wait(w.ui,lambda t:'The edge is no longer at the stored point. Pick it again.' in t,'stranded point refused')
legacy[-1]['fillet']['edges']=[[30,5,20]]
with opened(write('legacy-on-edge',legacy,10)) as w:
    w.measure('Fillet 1',80000-removed(200))
print('ok   version 10 uses a point on its edge and refuses a distant one',flush=True)

def rect(i,x=0): return dict(id=i,type='rect',center=[x,0],size=[60,40])
def sketch(i,name,loops): return item(i,name,sketch=dict(plane='xz',outlines=loops))
def prism(i,sk): return item(i,f'Extrude {i//2}',extrude=dict(sketch=sk,height=10,both=False))
tour=write('tour',[sketch(1,'Sketch 1',[rect(1)]),prism(2,1),
           sketch(3,'Sketch 2',[dict(id=2,type='circle',center=[0,0],radius=5)]),prism(4,3),
           item(5,'Cut 1',combine=dict(mode='cut',inputs=[2,4]))])
bore=math.pi*25*10
with opened(tour) as w:
    w.measure('Cut 1',24000-bore)
    w.pick((60,10,40),(30,5,0),'Fillet','Cut 1')
    w.measure('Fillet 1',24000-bore-removed(40))
    w.edit_outline((60,10,40),(0,-5,20))
    w.field(4,200)
    w.press('Finish Sketch')
    w.measure('Fillet 1',80000-bore-removed(40))
    w.save(tour)
    w.frame('tour-resized')
print('ok   resized sketch, cut and named fillet from the README tour',flush=True)

hole=write('hole-and-chamfer',[box()])
with opened(hole) as w:
    w.measure('Plate',24000)
    w.pick((60,10,40),(0,5,0),'Hole','Plate')
    w.field(2,4)
    w.measure('Hole 1',24000-math.pi*2.5**2*4)
    w.select('Plate'); w.field(1,100); w.field(2,24)
    space=100*24*40
    w.measure('Hole 1',space-math.pi*2.5**2*4)
    w.pick((100,24,40),(2.5,12,0),'Chamfer','Hole 1')
    w.select('Hole 1'); w.field(1,16)
    # Rim bevel removes a conical frustum less the existing cylindrical bore.
    volume=space-math.pi*(8**2*4+8+1/3)
    w.measure('Chamfer 1',volume)
    data=w.save(hole,14)
    assert any(f['item']==2 and f['role']=='wall' for f in data['items'][-1]['pick_names'][0]['faces'])
    w.frame('hole-and-rim')
print('ok   blind hole follows top, chamfer follows the resized rim',flush=True)

gone=write('removed-line',[sketch(1,'Sketch 1',[rect(1),rect(2,100)]),prism(2,1)])
with opened(gone) as w:
    w.measure('Extrude 1',48000)
    w.pick((160,10,40),(-20,5,0),'Fillet','Extrude 1')
    w.measure('Fillet 1',48000-removed(40))
    data=w.save(gone)
    name=data['items'][-1]['pick_names'][0]['description']
    assert 'Line ' in name
    w.edit_outline((160,10,40),(-20,-5,0))
    w.rc('key','c=Delete','wait=1')
    w.press('Finish Sketch')
    w.select('Extrude 1 (failed)')
    wait(w.ui,lambda t:'Sketch 1 has no closed outline' in t and 'Fillet 1 (waiting for ' in t,'open island')
    w.select('Sketch 1'); w.press('Edit Sketch'); w.press('Line')
    for z in (20,-20): w.click_on_top((160,10,40),(-20,-5,z),sketch=True)
    w.press('Finish Sketch')
    w.select('Fillet 1 (failed)')
    wait(w.ui,lambda t:name+' is gone' in t,'missing edge and feature name')
    w.frame('missing-edge')
print('ok   removing the sketch lines reports the missing named edge',flush=True)
# Select each properties panel while its mesh is being checked. Compare the actual
# editable rectangles, including fields clipped by the scroll view, on both pictures.
def check_panel(label, items, target, version):
    last=max(i['id'] for i in items)
    source=item(last+1,'Delay source',shape=dict(type='box',width=21,height=12,depth=16))
    rounded=item(last+2,'Delay',fillet=dict(source=last+1,radius=1,edges=[]),suppressed=False)
    rounded['position']=[100,0,0]
    file=write('panel-'+label,[source,rounded]+items,max(4,version))
    def fields(tree):
        return re.findall(r'#([0-9a-f]+) text_field .*? (\d+,[-\d]+ \d+x\d+|offscreen)',tree)
    with opened(file) as w:
        w.select(target)
        sketch_panel=label=='sketch'
        # The preview is the picture while the exact body is still being checked. A build that
        # has already settled when the panel is first read leaves nothing to compare: say so.
        before=wait(w.ui,lambda t: 'closed outline' in t if sketch_panel
            else ('checking exact geometry' in t or 'mm3' in t) and len(fields(t))>=4,label+' preview')
        if not sketch_panel and 'checking exact geometry' not in before:
            print('note  '+label+': the build had settled before the panel was first read; no preview to compare',flush=True)
        first=fields(before)
        assert len(first)>=4,(label,first)
        if label=='box': w.rc('grab','out='+str(out/'panel-box-preview.png'))
        if sketch_panel:
            w.select('Delay')
            wait(w.ui,lambda t:'mm3' in t and 'checking exact geometry' not in t,'reference body settled')
            w.select(target)
        after=wait(w.ui,lambda t: ('closed outline' if sketch_panel else 'mm3') in t and 'checking exact geometry' not in t,label+' settled')
        if label=='box': w.rc('grab','out='+str(out/'panel-box-final.png'))
        final=fields(after)
        # Hole's face-coordinate inputs can first become editable at publication.
        if label=='hole' and len(final)==len(first)+2:
            assert final[:3]+final[5:]==first,(label,first,final)
        else:
            assert final==first,(label,first,final)
        print('ok   fixed field positions on '+label,flush=True)

check_panel('box',[box()],'Plate',3)
for shape in [dict(type='cylinder',radius=8,height=12),dict(type='sphere',radius=8),
              dict(type='cone',radius=8,top_radius=2,height=12),dict(type='torus',radius=8,tube=2)]:
    check_panel(shape['type'],[item(1,'Test shape',shape=shape)],'Test shape',3)
check_panel('shell',[box(),item(2,'Shell panel',shell=dict(source=1,thickness=1,open=None),suppressed=False)],'Shell panel',4)
for sample,targets in [
    ('bracket', [('sketch','Sketch 1'),('extrude','Extrude 1'),('combine','Union 1'),('hole','Hole 1'),
                 ('pattern','Linear Pattern 1'),('mirror','Mirror 1'),('fillet','Fillet 1'),('chamfer','Chamfer 1')]),
    ('plate',[('revolve','Revolve 1')]),
    ('handle-and-funnel',[('sweep','Sweep 1'),('loft','Loft 1')])
]:
    data=json.loads((root/'samples'/(sample+'.solid')).read_text())
    for label,target in targets:
        end=next(n for n,i in enumerate(data['items']) if i['name']==target)
        check_panel(label,data['items'][:end+1],target,data['version'])

print('PASS')
PY
demo_passed
