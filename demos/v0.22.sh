#!/bin/sh
# Sketch against edges of the actual solid on the hidden release window.
set -eu
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.22.XXXXXX")}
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
    raise AssertionError(f'{label}: {value}')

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
    def toggle(self,label):
        self.rc('ui','act',f'q=role=check_box name="{label}"','toggle','wait=1')
    def volume(self, item, target):
        self.press(item)
        def matches(ui):
            match = re.search(r'mm, volume ([\d.]+) mm3', ui)
            return match and abs(float(match[1])-target) < .002 and 'checking exact geometry' not in ui and 'approximate:' not in ui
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
def opened(file, **environment):
    w=Window()
    w.file=file
    with (out/(file.stem+'.log')).open('a') as log:
        w.proc=subprocess.Popen([app,'--remote',file],env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',**environment),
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
    w.expect('button "Finish Sketch"'); w.expect('Pick a support edge or face'); w.press('Pick')

plate=document('converted-boss',[box(1,'Plate',80,10,60)])
size=(80,10,60)
with opened(plate) as w:
    w.volume('Plate',48000); sketch_on(w)
    w.key('KeyF')
    w.frame('plate-before-convert'); w.point(40,0,size=size,height=5)
    w.expect('Shift-click a sketch item')
    w.point(0,-30,shift=True,size=size,height=5)
    w.expect('2 support edges selected')
    w.press('Convert'); w.expect('Converted 2 support edges')
    w.key('Escape'); w.frame('converted-edges')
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
    w.press('Iso'); w.press('Fit'); w.frame('flush-boss')
    assert len(next(i['sketch']['part_curves'] for i in data['items'] if 'sketch' in i))==2
with opened(plate) as w:
    w.volume('Union 1',want)
print('ok  converted and drawn boss follows both plate edges and reopens',flush=True)

def bracket(label):
    base=box(1,'Foot',80,6,30);base['position']=[0,-27,12]
    wall=box(2,'Wall',80,60,6)
    return document(label,[base,wall,item(3,'Bracket',combine=dict(mode='union',inputs=[1,2]))])

def stock(w,h):
    # The 6-mm foot and wall overlap along the rear strip of the foot.
    return 80*6*30+w*h*6-80*6*6

for as_hole in [False,True]:
    path=bracket('edge-hole' if as_hole else 'edge-dimensions')
    result='Hole 1' if as_hole else 'Cut 1'
    with opened(path) as w:
        w.volume('Bracket',stock(80,60))
        w.press('Select'); w.press('Front'); w.key('KeyF')
        def wall(x,y,**opts): return w.point(x,-y,size=(80,60,30),height=-9,**opts)
        wall(20,15); w.expect('Picked: 1 face')
        if as_hole:
            w.press('Hole'); w.expect('Created Hole 1')
            w.field(1,7)
            w.volume(result,stock(80,60)-6*math.pi*3.5**2)
            w.press('From two edges'); w.expect('Pick the first straight edge')
            w.press('Front'); w.key('KeyF')
            wall(40,8); w.expect('Pick the second straight edge')
            wall(6,30); w.expect('Hole placed by its distances from two edges')
            w.expect('Edge 1'); w.expect('Edge 2')
            w.field(3,20); w.field(4,15)
        else:
            w.press('Sketch on Face'); w.expect('button "Finish Sketch"')
            w.key('KeyF')
            w.press('Circle'); wall(20,15); w.field(0,7)
            w.expect('1 closed outline'); w.press('Pick')
            for x,y,v in [(40,6,20),(0,30,15)]:
                w.expect('Pick a support edge or face'); wall(x,y); w.expect('Shift-click a sketch item')
                wall(20,15,shift=True); w.press('Dimension')
                w.expect('Added D'); w.field(2,v)
            w.frame('bracket-dimensions')
            w.finish(); w.press('Extrude Cut')
            w.volume(result,stock(80,60)-6*math.pi*3.5**2)
        w.press('Wall'); w.field(1,120); w.field(2,90)
        target=stock(120,90)-6*math.pi*3.5**2
        w.volume(result,target)
        w.press('Front'); w.key('KeyF')
        # At the new rim a part pick must be an edge. A point at the old rim is now on the wall.
        def grown(x,y): return w.point(x,-y,size=(120,90,30),height=-9)
        grown(43.5,30); w.expect('Picked: 1 edge')
        grown(23.5,15); w.expect('Picked: 1 face')
        w.frame('wall-'+('hole' if as_hole else 'cut'))
        data=w.save()
        if as_hole:
            assert len(next(i['pick_names'] for i in data['items'] if 'hole' in i))==3
            w.press(result);w.press('Use X and Y');w.expect('Hole placed by X and Y at its current centre')
            w.press('Undo');w.expect('button "Use X and Y"')
    with opened(path) as w: w.volume(result,target)
    print('ok  7 mm wall bore at 20 and 15 after resizing, '+result,flush=True)

def cylinder(i,name,r,h,cy=0):
    result=item(i,name,shape=dict(type='cylinder',radius=r,height=h))
    result['position'][1]=cy
    return result

flange=document('repair-bore',[cylinder(1,'Disc',50,10),cylinder(2,'Hub',25,20,15),
    item(3,'Join',combine=dict(mode='union',inputs=[1,2]))])
with opened(flange) as w:
    w.volume('Join',math.pi*(25000+12500))
    w.press('Top'); w.key('KeyF')
    w.point(0,0,size=(100,30,100),height=15)
    w.expect('Picked: 1 face'); w.press('Hole'); w.expect('Created Hole 1')
    w.field(1,40)
    w.volume('Hole 1',math.pi*(37500-12000))
    w.press('Join'); w.press('Delete')
    # v0.34: Delete names the Hole built on the Hub's face; Join alone goes and the Hole fails.
    w.press('Delete Join only')
    w.press('Hole 1 (failed)'); w.expect('is gone')
    w.press('Top'); w.key('KeyF')
    w.press('Use Pick')
    w.point(27,13,size=(100,10,100),height=5)
    w.expect('Picked: 1 face'); w.press('Use Pick')
    w.expect('Updated Hole 1'); w.expect('Kept the hole centre on the new face')
    w.frame('repaired-bore')
    w.volume('Hole 1',math.pi*21000)
    data=w.save()
    at=next(i['hole']['at']['point'] for i in data['items'] if 'hole' in i)
    assert all(abs(a-b)<1e-5 for a,b in zip(at,[0,5,0])),at
print('ok  repair onto the disc after deleting the hub keeps the axial bore and reports it',flush=True)

annulus=document('move-across-void',[cylinder(1,'Outer',10,10),cylinder(2,'Centre bore',3,20),
    item(3,'Annulus',combine=dict(mode='cut',inputs=[1,2])),
    item(4,'Hole 1',suppressed=False,hole=dict(source=3,diameter=1,depth=None,
        at=dict(point=[-8,5,0],normal=[0,1,0])))],4)
with opened(annulus) as w:
    ring_volume=math.pi*(100-9-.25)*10
    w.volume('Hole 1',ring_volume)
    w.expect('button "Centre"')
    w.field(3,0); w.expect('Edit the other coordinate');w.frame('hole-coordinate-draft')
    w.field(4,8); w.volume('Hole 1',ring_volume)
    for vals,action in [((0,8),'Undo'),((-8,0),'Redo')]:
        fields=re.findall(r'text_field ="([^"]*)"',w.ui())
        assert [float(x) for x in fields[3:5]]==list(vals),fields
        w.press(action);w.volume('Hole 1',ring_volume);w.expect('button "Centre"')
    data=w.save()
    assert next(i['hole']['at']['point'] for i in data['items'] if 'hole' in i)==[0,5,-8]
print('ok  both hole coordinates change across the void in one undo step',flush=True)
# A construction line records a corner and an incident edge; a drawn circle records
# the centre of the bore. All three anchors move on screen after editing the input.
plate=box(1,'Plate',60,10,40)
seed=item(2,'Seed hole',suppressed=False,hole=dict(source=1,diameter=10,depth=None,
    at=dict(point=[10,5,0],normal=[0,1,0])))
spare=item(3,'Datum hole',suppressed=False,hole=dict(source=2,diameter=5,depth=None,
    at=dict(point=[-14,5,15],normal=[0,1,0])))
snapped=document('part-snaps',[plate,seed,spare],4)
with opened(snapped) as w:
    w.volume('Datum hole',10*(2400-(25+6.25)*math.pi))
    w.press('Top');w.key('KeyF');w.point(-10,6,height=5)
    w.expect('Picked: 1 face');w.press('Sketch on Face')
    w.expect('Pick a support edge or face');w.key('KeyF')
    w.press('Circle');w.point(10,0,height=5);w.field(0,14)
    w.expect('Snapped to the part')
    w.press('Centreline');w.point(-30,-20,height=5);w.point(30,7,height=5)
    w.expect('Snapped to the part')
    w.finish();w.press('Extrude Cut');w.volume('Cut 1',10*(2400-(49+6.25)*math.pi))
    w.press('Plate');w.field(1,90);w.field(3,60)
    w.press('Seed hole');w.expect('button "Centre"');w.field(3,-12)
    target=10*(90*60-(49+6.25)*math.pi)
    w.volume('Cut 1',target)
    data=w.save()
    sk=next(i['sketch'] for i in data['items'] if 'sketch' in i)
    assert len(sk['part_curves'])==3,sk
    w.edit();w.press('Pick');w.key('KeyF');w.expect('Pick a support edge or face')
    for x,z in [(-45,-30),(-12,0)]:
        w.point(x,z,size=(90,10,60),height=5)
        w.expect(f'at ({x}, {-z})')
    w.frame('point-and-rim')
    w.finish()
    w.press('Seed hole');w.toggle('Suppressed')
    w.press('Sketch 1 (failed)');w.expect('Seed hole wall');w.expect('is gone')
    w.expect('Cut 1 (waiting for ');w.frame('missing-edge')
    w.press('Undo');w.volume('Cut 1',target)
    w.press('Redo');w.expect('Cut 1 (waiting for ')
    def pick_missing_centre():
        w.press('Sketch 1 (failed)');w.press('Edit Sketch');w.press('Pick');w.key('KeyF')
        w.expect('Pick a support edge or face')
        w.point(-12,0,size=(90,10,60),height=5);w.expect('at (-12, 0)')
    pick_missing_centre()
    w.press('Replace Reference');w.expect('Pick the replacement support edge')
    w.point(-11.5,15,size=(90,10,60),height=5);w.expect('Reference updated to')
    w.finish();w.volume('Cut 1',10*(90*60-49*math.pi))
    w.press('Undo');w.expect('Cut 1 (waiting for ')
    pick_missing_centre()
    w.press('Release Reference');w.expect('Released the relation to the part')
    w.finish();w.volume('Cut 1',target);w.frame('released-point')
    w.press('Undo');w.expect('Cut 1 (waiting for ')
    w.press('Undo');w.volume('Cut 1',target)
with opened(snapped) as w: w.volume('Cut 1',target)
print('ok  corner, edge and concentric snaps follow the part; missing rim, undo, redo and reopen',flush=True)

# Use the wall example with only its D1 locating dimension. Fix can still
# hold the other coordinate. A later wall change makes D1 impossible.
conflict=out/'contradiction.solid'
contradiction=json.loads((out/'edge-dimensions.solid').read_text())
sketch=next(i['sketch'] for i in contradiction['items'] if i['name']=='Sketch 1')
targets=[c for c in sketch['constraints'] if c['type']=='distance_to_line' and c['number']==2]
assert len(targets)==1
sketch['constraints'].remove(targets[0])
# The source has been resized since the points were saved. Start from the
# centre shown by the two dimensions at that size.
centre=next(p for p in sketch['points'] if p['id']==targets[0]['point'])
centre['at']=[40.,30.]
conflict.write_text(json.dumps(contradiction))
with opened(conflict) as w:
    w.volume('Cut 1',stock(120,90)-6*math.pi*3.5**2)
    w.edit();w.press('Pick');w.key('KeyF');w.expect('Pick a support edge or face')
    w.point(40,-30,size=(120,90,30),height=-9)
    w.expect('at (40, 30)');w.press('Fix');w.expect('Fix added')
    w.finish();w.press('Wall');w.field(1,100)
    w.press('Sketch 1 (failed)');w.expect('conflict with Distance Point 1 to Line 1 = 20 mm.')
    w.expect('Cut 1 (waiting for ');w.frame('conflicting-dimension')
    w.press('Undo');w.volume('Cut 1',stock(120,90)-6*math.pi*3.5**2)
print('ok  changing the support reports the conflicting dimension and Undo restores the cut',flush=True)
# A triangle-only body keeps its sketch at the picked height until explicitly reattached.
fixed=document('mesh-only-stock',[box(1,'Stock',60,10,40)])
with opened(fixed,SOLID_ENGINE='mesh') as w:
    w.press('Stock');w.expect('about ')
    w.press('Select');w.press('Top');w.key('KeyF');w.point(0,0,height=5)
    w.expect('Picked: 1 face');w.press('Sketch on Face');w.expect('button "Finish Sketch"')
    w.expect('its body is built from triangles');w.expect('Use Replace Reference')
    w.expect('Parallel to Top, 5 mm from it');w.expect('button "Sketch 1 (fixed)"')
    w.frame('fixed-face');w.press('Convert');w.expect('Part references need an exact support body.')
    w.press('Circle');w.point(6,-5,height=5);w.field(0,2);w.expect('1 closed outline')
    w.finish()
    saved=w.save()
    assert not any(i.get('sketch',{}).get('part_curves') for i in saved['items'])
    sketch=next(i for i in saved['items'] if 'sketch' in i)
    assert abs(sketch['position'][1]-5)<1e-7 and not sketch['sketch'].get('support')
with opened(fixed) as w:
    w.volume('Stock',24000);w.press('Top');w.key('KeyF');w.press('Select')
    w.press('Sketch 1 (fixed)');w.expect('Parallel to Top, 5 mm from it')
    w.press('Replace Reference');w.expect('Pick a named flat face')
    w.point(8,9,height=5);w.expect('Picked: 1 face');w.press('Replace Reference')
    w.expect('Updated Sketch 1');w.expect('button "Sketch 1"')
    assert next(i['sketch'] for i in w.save()['items'] if 'sketch' in i)['support']['body']==1
print('ok  a triangle-only body saves a fixed sketch without references; Replace Reference attaches it after reopen',flush=True)
PY
demo_passed
