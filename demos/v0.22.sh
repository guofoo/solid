#!/bin/sh
# Sketch against edges of the actual solid on the hidden release window.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.22.XXXXXX")}
mkdir -p "$out"
python3 - "$root" "$out" <<'PY'
import contextlib, json, math, os, re, struct, subprocess, sys, tempfile, time
from pathlib import Path

root, out = (Path(p).resolve() for p in sys.argv[1:])
app, remote = (root/'target/release'/p for p in ('solid','solid-remote'))

def wait(read, predicate, label):
    until = time.monotonic() + 32
    while time.monotonic() < until:
        value = read()
        if predicate(value):
            return value
        time.sleep(.08)
    raise AssertionError(f'{label}: {str(value)[-2700:]}')

class Window:
    def rc(self, *args):
        return subprocess.run([remote, str(self.proc.pid), *args], text=True, capture_output=True, timeout=8).stdout
    def ui(self):
        return self.rc('ui')
    def expect(self, text):
        return wait(self.ui, lambda ui: text in ui, text)
    def press(self, name):
        self.expect(f'button "{name}"')
        assert 'handled:' in self.rc('ui', 'act', f'q=role=button name="{name}"', 'press', 'wait=1'), name
    def key(self, key):
        self.rc('key', f'c={key}', 'wait=1')
    def field(self,index,text):
        node=self.rc('ui','find','role=text_field',f'nth={index}')
        m=re.search(r'#([0-9a-f]+) text_field(?: ="([^"]*)")?',node)
        assert m,node
        assert 'handled:' in self.rc('ui','type',f'node={m[1]}',f't={text}','from=0',f'to={len(m[2] or "")}')
        self.rc('key','c=ReturnKey','wait=1')
    def frame(self, name):
        file = out/(name+'.png')
        self.rc('grab', 'out='+str(file))
        assert file.stat().st_size > 1000
    def volume(self, item, target):
        self.press(item)
        def matches(ui):
            match = re.search(r'mm, volume ([\d.]+) mm3', ui)
            return match and abs(float(match[1])-target) < .002 and 'checking exact geometry' not in ui
        wait(self.ui, matches, f'{item} exact volume {target:.3f}')
    def at(self, x, down, size=(60,10,40), height=-5, center=(0,0)):
        # Plane coordinates in a fitted top view. height is relative to the bounds' centre.
        canvas = self.rc('ui', 'find', 'role=canvas')
        left, top, w, h = map(float, re.search(r'(\d+),(\d+) (\d+)x(\d+)', canvas).groups())
        tangent = math.tan(math.radians(16))
        if size is None:
            px = min(w,h)/200
        else:
            half = min(math.atan(tangent*w/h), math.radians(16))
            depth = 1.08*math.hypot(*size)/2/math.sin(half)-height
            px = h/(2*tangent*depth)
        return round(left+w/2+(x-center[0])*px), round(top+h/2+(down-center[1])*px)
    def point(self, *args, shift=False, alt=False, **options):
        xy = self.at(*args, **options)
        for event in ['move','click']:
            self.rc('mouse', f'k={event}', f'x={xy[0]}', f'y={xy[1]}', *(['shift=1'] if shift else ['alt=1'] if alt else []), 'wait=1')
        return xy
    def edit(self):
        self.press('Sketch 1')
        self.press('Edit Sketch')
        self.expect('button "Finish Sketch"')
    def finish(self):
        self.press('Finish Sketch')
    def save(self):
        before = self.file.read_bytes()
        self.press('Save')
        self.expect('Saved '+str(self.file))
        def saved():
            data = self.file.read_bytes()
            return json.loads(data) if data != before else None
        return wait(saved, lambda d: d is not None, 'new document saved')

@contextlib.contextmanager
def opened(file):
    w=Window()
    w.file=file
    with (out/(file.stem+'.log')).open('a') as log:
        w.proc=subprocess.Popen([app,'--remote',file],env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1'),
                                stdout=log,stderr=log)
        try:
            ui = w.expect('button "Select"')
            if 'button "Perspective"' in ui:
                w.press('Perspective')
                w.expect('Perspective view')
            yield w
        finally:
            if w.proc.poll() is None:
                w.rc('quit')
                w.proc.wait(timeout=15)
            assert w.proc.poll() is not None

def item(i, name, **kind):
    return dict(id=i,name=name,position=[0,0,0],rotation=[0,0,0],color=[138,160,186],visible=True,**kind)


def box(i,name,w,h,d):
    return item(i,name,shape=dict(type='box',width=w,height=h,depth=d))

def document(label,items,version=3):
    path=out/(label+'.solid')
    path.write_text(json.dumps(dict(format='solid-document',version=version,units='mm',next_id=max(i['id'] for i in items)+1,items=items)))
    return path

def sketch_on(w,face='Top'):
    w.press('Select'); w.press(face); w.key('KeyF')
    w.point(0,0,height=5)
    w.expect('Picked: 1 face'); w.press('Sketch on Face')
    w.expect('button "Finish Sketch"'); w.press('Pick')

plate=document('converted-boss',[box(1,'Plate',80,10,60)])
size=(80,10,60)
with opened(plate) as w:
    w.volume('Plate',48000); sketch_on(w)
    w.key('KeyF')
    w.point(40,0,size=size,height=5)
    w.expect('Shift-click a sketch item')
    w.point(0,-30,shift=True,size=size,height=5)
    w.expect('2 support edges selected')
    w.press('Convert'); w.expect('Converted 2 support edges')
    w.frame('converted-edges')
    w.press('Line')
    w.point(-40,-30,size=size,height=5)
    w.point(0,6,size=size,height=5)
    w.point(40,30,size=size,height=5)
    w.expect('1 closed outline')
    w.finish()
    w.press('Extrude')
    w.volume('Union 1',48000+(80*60/2+3*80)*10)
    for dim,v in [(1,120),(3,90)]:
        w.press('Plate'); w.field(dim,v)
    want=120*10*90+(120*90/2+3*120)*10
    w.volume('Union 1',want)
    data=w.save()
    w.frame('flush-boss')
    assert len(next(i['sketch']['part_curves'] for i in data['items'] if 'sketch' in i))==2
with opened(plate) as w:
    w.volume('Union 1',want)
print('ok  converted and drawn boss follows both plate edges and reopens',flush=True)
PY
