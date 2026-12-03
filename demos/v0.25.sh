#!/bin/sh
# Sketch edits, persisted relations and exact solids on the hidden GPU window.
set -eu
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.25.XXXXXX")}
mkdir -p "$out"
SOLID_LOCK_DIR=$(mktemp -d "$(cd "$out" && pwd)/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
python3 - "$root" "$out" <<'PY'
from contextlib import contextmanager
import json, math, os, re, subprocess, sys, time
from pathlib import Path

HANG_SECONDS = int(os.environ["SOLID_TEST_HANG_SECONDS"])

root, out = (Path(v).resolve() for v in sys.argv[1:])
app = root/'target/release/solid'
remote = app.with_name('solid-remote')

class Window:
    def rc(self, *args):
        return subprocess.run([remote, str(self.proc.pid), *args], capture_output=True,
                              text=True, timeout=HANG_SECONDS).stdout
    def ui(self):
        return self.rc('ui')
    def expect(self, text):
        until = time.monotonic() + HANG_SECONDS
        while time.monotonic()<until:
            tree = self.ui()
            if text in tree:
                return tree
            time.sleep(.08)
        raise AssertionError(f'{self.path.name}: wanted {text!r}\n{tree[-3600:]}')
    def press(self, name):
        self.expect(f'button "{name}"')
        answer = self.rc('ui','act',f'q=role=button name="{name}"','press','wait=1')
        assert 'handled:' in answer, (name,answer)
    def field(self, n, value, enter=True):
        node = self.rc('ui','find','role=text_field',f'nth={n}')
        m = re.search(r'#([0-9a-f]+) text_field(?: ="([^"]*)")?', node)
        assert m, node
        reply = self.rc('ui','type',f'node={m[1]}',f't={value}','from=0',f'to={len(m[2] or "")}')
        assert 'handled:' in reply,reply
        if enter: self.rc('key','c=ReturnKey','wait=1')
    def point(self, u, v, shift=False):
        # An empty Front sketch opens on a 200 mm field. Remain in that edit view until Finish.
        rect = self.rc('ui','find','role=canvas')
        x,y,w,h = map(int,re.search(r'(\d+),(\d+) (\d+)x(\d+)',rect).groups())
        mm = min(w,h)/200
        pos = [f'x={round(x+w/2+u*mm)}', f'y={round(y+h/2-v*mm)}']
        self.rc('mouse','k=move',*pos,'wait=1')
        self.rc('mouse','k=click',*pos,f'shift={int(shift)}','wait=1')
    def frame(self, name):
        dest=out/(name+'.png')
        self.rc('grab','out='+str(dest))
        assert dest.stat().st_size>1000
    def volume(self, volume):
        self.press('Extrude 1')
        until=time.monotonic() + HANG_SECONDS
        while time.monotonic()<until:
            tree=self.ui()
            found=re.search(r'mm, volume ([\d.]+) mm3',tree)
            if found and abs(float(found[1])-volume)<.002 and 'checking exact geometry' not in tree: return
            time.sleep(.1)
        raise AssertionError(f'{self.path}: expected exact {volume} mm3\n{tree[-2600:]}')
    def draw_circle(self, center, diameter):
        self.press('Circle'); self.point(*center); self.field(0,diameter)
        self.expect('closed outline')
    def picks(self, *positions):
        self.press('Pick')
        for i,xy in enumerate(positions): self.point(*xy,shift=i>0)
        if len(positions)>1: self.expect(f'{len(positions)} sketch items selected')
    def operation(self, name, size, count):
        self.field(0,size,enter=False)
        self.press(name)
        self.expect(f'Created {count} linked sketch curve')
    def finish(self, volume, history):
        self.press('Finish Sketch'); self.press('Extrude'); self.volume(volume)
        # Replay every edit, including the first Sketch Front and the last Extrude.
        notes=[]
        for i in range(48):
            self.press('Undo')
            tree=self.expect('Undo ')
            notes.append(tree)
            if 'button "Sketch 1"' not in tree: break
        else: raise AssertionError('undo did not reach the empty document')
        for name in history:
            assert any(f'Undo {name}' in t for t in notes),name
        for _ in notes:
            self.press('Redo'); self.expect('Redo ')
        self.volume(volume); self.press('Save'); self.expect('Saved '+str(self.path))
        self.frame(self.path.stem+'-solid')
        return json.loads(self.path.read_text())['items'][0]['sketch']

@contextmanager
def opened(path):
    w=Window()
    w.path=path
    with (out/(path.stem+'.log')).open('a') as log:
        w.proc=subprocess.Popen([app,'--remote',path],stdout=log,stderr=log,
                                env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1'))
        try:
            w.expect('button "Select"')
            yield w
        finally:
            if w.proc.poll() is None:
                w.rc('quit'); w.proc.wait(timeout=HANG_SECONDS)
            assert w.proc.poll() is not None

def empty(name):
    path=out/(name+'.solid')
    path.write_text(json.dumps(dict(format='solid-document',version=1,units='mm',next_id=1,items=[])))
    return path

def start(w):
    w.press('Sketch Front'); w.expect('Line: click the corners')
    w.rc('ui','act','q=role=check_box name="Marks"','toggle','wait=1')

def close(a,b): return math.isclose(a,b,abs_tol=1e-5)
def curves(s,kind): return [c for c in s['curves'] if c['type']==kind and not c.get('construction')]
def points(s): return {p['id']:p['at'] for p in s['points']}

plate=empty('vents')
volume=(120*70-5*(20*8+math.pi*4**2))*10
with opened(plate) as w:
    start(w); w.press('Centre Rectangle'); w.point(0,0); w.field(0,'10cm x 70')
    w.expect('Added Centre Rectangle'); w.press('Length 1 = 100 mm')
    w.expect('Length 1 = 100 mm'); w.field(2,'120'); w.expect('Length 1 = 120 mm')
    w.press('Slot'); w.point(-10,-24); w.point(10,-24); w.field(0,'8')
    w.expect('2 closed outlines')
    w.picks((0,-28),(14,-24),(0,-20),(-14,-24))
    w.operation('Sketch Row','2+3, 12mm, Y',16); w.expect('6 closed outlines')
    w.frame('five-vents')
    s=w.finish(volume,['Centre Rectangle','Sketch Row'])
    p=points(s)
    rect=next(o for o in s['outlines'] if o.get('rectangle'))
    lines={e['id']:e for e in curves(s,'line')}
    corners=[p[lines[k]['a']] for k in rect['curves']]
    assert all(close(abs(x),60) and close(abs(y),35) for x,y in corners),corners
    assert len(curves(s,'arc'))==10 and len(s['outlines'])==6
with opened(plate) as w: w.volume(volume)
print(f'ok   centred 100 x 70 rectangle widened to 120, five linked vents, undo/redo, reopened {volume:.3f} mm3',flush=True)

bosses=empty('bosses')
volume=4*math.pi*5**2*10
with opened(bosses) as w:
    start(w); w.draw_circle((20,20),'1cm')
    w.picks((25,20)); w.press('Dimension'); w.expect('The driving dimension is redundant'); w.expect('Diameter 1 = 10 mm')
    w.press('Centreline'); w.point(0,0); w.point(0,50)
    w.expect('Centreline added'); w.point(0,0); w.point(50,0); w.expect('Centreline added')
    w.picks((25,20),(0,32)); w.press('Sketch Mirror'); w.expect('Created 1 linked sketch curve')
    w.picks((25,20),(-25,20),(30,0)); w.press('Sketch Mirror'); w.expect('Created 2 linked sketch curves')
    w.picks((20,20)); w.expect('Point 1 at (20, 20)'); w.field(2,'26')
    w.expect('Point 1 at (26, 20)'); w.frame('moved-bosses')
    s=w.finish(volume,['Circle','Sketch Mirror'])
    p=points(s)
    actual=sorted((round(p[c['center']][0],5),round(p[c['center']][1],5)) for c in curves(s,'circle'))
    assert actual==[(-26.,-20.),(-26.,20.),(26.,-20.),(26.,20.)],actual
with opened(bosses) as w: w.volume(volume)
print(f'ok   typed diameter, two mirrors and moved seed, four bosses reopened at {volume:.3f} mm3',flush=True)

groove=empty('groove')
volume=math.pi*(29**2-25**2)*10
with opened(groove) as w:
    start(w); w.draw_circle((0,0),'40')
    w.picks((20,0)); w.press('Dimension'); w.expect('The driving dimension is redundant'); w.expect('Diameter 1 = 40 mm')
    w.picks((-20,0)); w.press('Offset'); w.expect('signed distance in Size'); w.field(0,'4mm')
    w.expect('Created 1 linked sketch curve')
    w.press('Diameter 1 = 40 mm'); w.field(2,'50'); w.expect('Diameter 1 = 50 mm')
    w.frame('resized-offset')
    s=w.finish(volume,['Circle','Sketch Offset'])
    rings=curves(s,'circle')
    assert len(rings)==2 and rings[0]['center']==rings[1]['center']
    assert all(close(c['radius'],r) for c,r in zip(rings,[25,29])),rings
with opened(groove) as w: w.volume(volume)
print(f'ok   4 mm groove after changing the diameter, undo/redo and reopen at {volume:.3f} mm3',flush=True)

keyhole=empty('keyhole')
r,chord=20,16
segment=r*r*math.acos(chord/r)-chord*math.sqrt(r*r-chord*chord)
volume=(math.pi*r*r+24*48-segment)*10
with opened(keyhole) as w:
    start(w); w.draw_circle((0,0),'40')
    w.press('Rectangle'); w.point(16,-24); w.point(40,24); w.expect('2 closed outlines')
    w.press('Trim'); w.point(20,0); w.expect('Trimmed the curve')
    w.point(16,0); w.expect('1 closed outline, area')
    w.frame('trimmed-keyhole')
    s=w.finish(volume,['Trim'])
    assert len(s['outlines'])==1 and len(curves(s,'arc'))==1 and len(curves(s,'line'))==5
with opened(keyhole) as w: w.volume(volume)
print(f'ok   circle and rectangle trimmed at shared crossings, extruded and reopened at {volume:.3f} mm3',flush=True)
print('PASS')
PY
demo_passed
