#!/bin/sh
# Edit a finished plate on the hidden GPU window. All geometry changes go through the UI.
set -eu
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.17.XXXXXX")}
mkdir -p "$out"
SOLID_LOCK_DIR=$(mktemp -d "$(cd "$out" && pwd)/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
python3 - "$root" "$out" <<'PY'
import contextlib, json, math, os, re, struct, subprocess, sys, tempfile, time
from pathlib import Path

HANG_SECONDS = int(os.environ["SOLID_TEST_HANG_SECONDS"])

root, out = (Path(p).resolve() for p in sys.argv[1:])
app, remote = (root/'target/release'/p for p in ('solid','solid-remote'))

def wait(read, predicate, label):
    until = time.monotonic() + HANG_SECONDS
    while time.monotonic() < until:
        value = read()
        if predicate(value):
            return value
        time.sleep(.08)
    raise AssertionError(f'{label}: {str(value)[-2700:]}')

class Window:
    def rc(self, *args):
        return subprocess.run([remote, str(self.proc.pid), *args], text=True, capture_output=True, timeout=HANG_SECONDS).stdout
    def ui(self):
        return self.rc('ui')
    def expect(self, text):
        return wait(self.ui, lambda ui: text in ui, text)
    def press(self, name):
        self.expect(f'button "{name}"')
        assert 'handled:' in self.rc('ui', 'act', f'q=role=button name="{name}"', 'press', 'wait=1'), name
    def key(self, key):
        self.rc('key', f'c={key}', 'wait=1')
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
    def point(self, *args, **options):
        xy = self.at(*args, **options)
        for event in ['move','click']:
            self.rc('mouse', f'k={event}', f'x={xy[0]}', f'y={xy[1]}', 'wait=1')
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

def check_ink(frame, positions, color):
    # sips ships with macOS. Read the pixels from the same GPU frame saved by the demo.
    with tempfile.TemporaryDirectory(dir=out) as scratch:
        bmp = Path(scratch)/'frame.bmp'
        subprocess.run(['sips','-s','format','bmp',out/(frame+'.png'),'--out',bmp], check=True,
                       stdout=subprocess.DEVNULL, timeout=HANG_SECONDS)
        data=bmp.read_bytes()
    offset=struct.unpack_from('<I',data,10)[0]
    w,h,_,bits=struct.unpack_from('<iiHH',data,18)
    assert bits in (24,32)
    stride=(w*bits+31)//32*4
    def pixel(x,y):
        start=offset+(y if h<0 else h-1-y)*stride+x*(bits//8)
        return data[start:start+3][::-1]
    for x,y in positions:
        hits=sum(color(*pixel(xx,yy)) for xx in range(x-5,x+6) for yy in range(y-5,y+6))
        assert hits>=8,(frame,x,y,hits)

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
                w.proc.wait(timeout=HANG_SECONDS)
            assert w.proc.poll() is not None

def item(i, name, **kind):
    return dict(id=i,name=name,position=[0,0,0],rotation=[0,0,0],color=[138,160,186],visible=True,**kind)

plate=out/'plate.solid'
plate.write_text(json.dumps(dict(format='solid-document',version=3,units='mm',next_id=3,items=[
    item(1,'Sketch 1',sketch=dict(plane='xz',outlines=[dict(id=8,type='rect',center=[0,0],size=[60,40])])),
    item(2,'Extrude 1',extrude=dict(sketch=1,height=10,both=False))])))
repair=out/'repair.solid'
repair.write_bytes(plate.read_bytes())
rounded=60*(1-math.pi/4)*4
bore=10*math.pi*2.5**2
# The slanted end lengthens the rounded edge by half its distance inward from the side.
pointed=26000-rounded-.5*8*(5/6-math.pi/4)-bore
with opened(plate) as w:
    w.volume('Extrude 1',24000)
    w.press('Select'); w.press('Top'); w.key('KeyF')
    w.point(0,20,height=5); w.expect('Picked: 1 edge'); w.press('Fillet')
    w.volume('Fillet 1',24000-rounded)
    w.press('Top'); w.key('KeyF'); w.point(0,0,height=5); w.expect('Picked: 1 face'); w.press('Hole')
    w.volume('Hole 1',24000-rounded-bore)
    names=[i['pick_names'] for i in w.save()['items'] if 'pick_names' in i]
    w.edit(); w.point(30,0); w.expect('Selected Line 2')
    w.key('Delete'); w.expect('Deleted Line 2'); w.expect('The outline is open at 2 points')
    w.expect('0 closed outlines'); w.frame('open-ends')
    check_ink('open-ends',[w.at(30,20),w.at(30,-20)],lambda r,g,b:r>220 and 60<g<140 and b<50)
    w.press('Undo'); w.expect('1 closed outline'); w.press('Redo'); w.expect('The outline is open at 2 points')
    w.finish()
    w.press('Extrude 1 (failed)'); w.expect('Sketch 1 has no closed outline')
    w.frame('last-good-body')
    check_ink('last-good-body',[w.at(-10,7),w.at(10,-7)],lambda r,g,b: max(r,g,b)<210 and min(r,g,b)>60)
    w.edit(); w.press('Line')
    w.point(30,20); w.point(40,0); w.point(30,-20)
    w.expect('Closed outline'); w.expect('1 closed outline'); w.finish()
    w.volume('Hole 1',pointed)
    w.frame('pointed-end')
    print('ok   v3 plate, named fillet and hole, open ends, undo/redo and pointed end',flush=True)

    w.edit(); w.press('Rectangle')
    def pointed_xy(x,z): return w.point(x,z,size=(70,10,40),center=(5,0))
    pointed_xy(-15,-25); pointed_xy(5,-33)
    w.expect('2 closed outlines'); w.finish()
    w.volume('Hole 1',pointed+1600)
    w.edit(); w.press('Line')
    def islands_xy(x,z): return w.point(x,z,size=(70,10,53),center=(5,-6.5))
    islands_xy(-30,20); islands_xy(-36,21); w.key('Escape')
    w.expect('Lines branch at a point'); w.expect('2 closed outlines'); w.frame('branch')
    check_ink('branch',[w.at(-30,20,size=(70,10,53),center=(5,-6.5))],
              lambda r,g,b:r>150 and g<80 and 80<b<170)
    w.press('Undo'); w.expect('2 closed outlines'); w.press('Redo'); w.expect('Lines branch at a point')
    # Undo in an open sketch stays in this visit (v0.33.6): Finish Sketch, then the earlier
    # visits are taken back one by one as before.
    w.press('Undo'); w.expect('2 closed outlines'); w.press('Undo')
    w.expect('Sketch 1 is as it was opened. Finish Sketch before undoing earlier steps'); w.finish()
    for outlines in ['1 closed outline,', '0 closed outlines', '1 closed outline,']:
        w.press('Undo'); w.press('Sketch 1'); w.expect(outlines)
    for _ in range(3): w.press('Redo')
    w.press('Sketch 1'); w.expect('2 closed outlines')
    w.volume('Hole 1',pointed+1600)
    data=w.save()
    assert [i['pick_names'] for i in data['items'] if 'pick_names' in i]==names
    w.frame('two-islands')
with opened(plate) as w:
    w.volume('Hole 1',pointed+1600)
print('ok   second island keeps original picks, branch, undo and redo, exact volume after reopen',flush=True)

with opened(repair) as w:
    w.volume('Extrude 1',24000)
    w.press('Select'); w.press('Right'); w.key('KeyF')
    w.point(0,0); w.expect('Picked: 1 face'); w.press('Hole')
    through_side=24000-60*math.pi*2.5**2
    w.volume('Hole 1',through_side)
    old=w.save()['items'][-1]['pick_names'][0]
    assert 'Line 2' in old['description']
    w.edit(); w.point(30,0); w.expect('Selected Line 2'); w.key('Delete'); w.expect('The outline is open at 2 points')
    w.press('Line'); w.point(30,20); w.point(30,-20); w.expect('Closed outline'); w.finish()
    w.press('Hole 1 (failed)'); w.expect(old['description']+' is gone')
    w.press('Right'); w.key('KeyF'); w.press('Use Pick'); w.point(0,0); w.expect('Picked: 1 face'); w.press('Use Pick')
    w.volume('Hole 1',through_side)
    new=w.save()['items'][-1]['pick_names'][0]
    assert new['faces']!=old['faces'] and 'Line 5' in new['description']
print('ok   removed side named, replacement face repaired with Use Pick',flush=True)

lines=out/'lines.solid'
lines.write_text(json.dumps(dict(format='solid-document',version=1,units='mm',next_id=1,items=[])))
with opened(lines) as w:
    w.press('Sketch Top'); w.press('Line')
    corners=[(-20,10),(20,10),(20,-10),(-20,-10)]
    for i,p in enumerate(corners):
        w.point(*p,size=None); w.point(*corners[(i+1)%4],size=None)
        if i<3: w.key('Escape'); w.expect('The outline is open at 2 points')
    w.expect('1 closed outline'); w.finish(); w.press('Extrude'); w.volume('Extrude 1',8000)
    w.press('Undo'); w.expect('button "Sketch 1"'); w.press('Redo'); w.volume('Extrude 1',8000)
    assert len(w.save()['items'])==2
with opened(lines) as w: w.volume('Extrude 1',8000)
print('ok   rectangle from four separately committed Line gestures, extrude, undo/redo and reopen')
PY
demo_passed
