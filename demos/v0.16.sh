#!/bin/sh
# Work on a copy of the plate. Every measurement waits for the selected body's final result.
set -eu
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.16.XXXXXX")}
mkdir -p "$out"
SOLID_LOCK_DIR=$(mktemp -d "$(cd "$out" && pwd)/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
python3 - "$root" "$out" <<'PY'
import contextlib, json, math, os, re, shutil, struct, subprocess, sys, time
from pathlib import Path

HANG_SECONDS = int(os.environ["SOLID_TEST_HANG_SECONDS"])

root, out = (Path(arg).resolve() for arg in sys.argv[1:])
app, remote = (root/'target/release'/name for name in ('solid','solid-remote'))

def wait(read, condition, what):
    deadline = time.monotonic() + HANG_SECONDS
    while time.monotonic() < deadline:
        last = read()
        if condition(last):
            return last
        time.sleep(.08)
    raise AssertionError(f'{what}: {str(last)[-3200:]}')

class Window:
    def rc(self, *args):
        return subprocess.run([remote,str(self.proc.pid),*args],capture_output=True,text=True,timeout=HANG_SECONDS).stdout
    def ui(self):
        return self.rc('ui')
    def see(self, text):
        return wait(self.ui, lambda t: text in t, text)
    def press(self, name):
        self.see(f'button "{name}"')
        reply = self.rc('ui','act',f'q=role=button name="{name}"','press','wait=1')
        assert 'handled:' in reply,(name,reply)
    def rect(self, query):
        response = self.rc('ui','find','q='+query)
        m = re.search(r'([\d.]+),([\d.]+) ([\d.]+)x([\d.]+)',response)
        assert m,(query,response)
        return list(map(float,m.groups()))
    def click(self,x,y,shift=False):
        for event in ['move','click']:
            self.rc('mouse','k='+event,f'x={round(x)}',f'y={round(y)}',f'shift={int(shift)}','wait=1')
    def shift_row(self,name):
        x,y,w,h = self.rect(f'role=button name="{name}"')
        self.click(x+w/2,y+h/2,True)
    def top(self):
        self.press('Top'); self.press('Fit')
    def top_pick(self,dx,dz):
        x,y,w,h = self.rect('role=canvas')
        t = math.tan(math.radians(16))
        depth = 1.08*math.hypot(60,10,40)/2/math.sin(min(math.atan(t*w/h),math.radians(16)))
        scale = h/(2*t*depth)
        self.click(x+w/2+dx*scale,y+h/2+dz*scale)
    def field(self,n,old,new):
        def ready():
            node = self.rc('ui','find','role=text_field',f'nth={n}')
            return re.search(r'#([0-9a-f]+) text_field(?: ="([^"]*)")?',node)
        m = wait(ready,lambda m: m and (m[2] or '')==old,f'field {n} should read {old!r}')
        reply = self.rc('ui','type','node='+m[1],f't={new}','from=0',f'to={len(old)}')
        assert 'handled:' in reply,reply
        self.rc('key','c=ReturnKey','wait=1')
    def volume(self, near, tolerance=.01):
        def read():
            tree = self.ui()
            m = re.search(r'(?:volume|about) ([\d.]+) mm3',tree)
            if m and 'checking exact geometry' not in tree:
                return float(m[1])
        return wait(read, lambda v: v is not None and abs(v-near)<=tolerance,f'volume {near}')
    def save(self,path,predicate):
        self.press('Save')
        self.see(f'Saved {path}')
        return wait(lambda:json.loads(path.read_text()),predicate,'saved document')
    def frame(self,label):
        self.press('Iso'); self.press('Fit')
        path = out/(label+'.png')
        self.rc('grab','out='+str(path))
        assert path.stat().st_size > 2000

@contextlib.contextmanager
def opened(path):
    w=Window()
    with (out/(path.stem+'.log')).open('a') as log:
        w.proc=subprocess.Popen([app,'--remote',path],env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1'),stdout=log,stderr=log)
        try:
            w.see('button "Select"')
            yield w
        finally:
            if w.proc.poll() is None:
                w.rc('quit'); w.proc.wait(timeout=HANG_SECONDS)
            assert w.proc.poll() is not None

def export(path, name):
    dst=out/(name+'.stl')
    msg=subprocess.check_output([app,'--export-stl',dst,path],text=True, timeout=HANG_SECONDS)
    return msg,dst.read_bytes()

plate=out/'history-plate.solid'
shutil.copyfile(root/'demos/fixtures/history-plate.solid',plate)
with opened(plate) as w:
    w.press('Shell 1')
    w.volume(20030.879,.002)
    w.press('Union 1'); w.field(3,'0','-8')
    w.see('button "Mirror 1 (1 of 2 cut)"')
    w.press('Mirror 1 (1 of 2 cut)'); w.see('1 of 2 holes cut')
    w.press('Shell 1')
    tree=w.see('button "Mirror 1 (1 of 2 cut)"')
    assert '(waiting' not in tree and all(f'button "{name}"' in tree for name in ['Hole 1','Fillet 1','Chamfer 1','Fillet 2','Shell 1'])
    w.volume(19685.304,.002)
    w.frame('01-mirror-partly-cut-rest-built')
    data=w.save(plate,lambda d: next(i for i in d['items'] if 'combine' in i)['position'][0]==-8)
msg,without_mirror=export(plate,'surviving-shell')
assert 'without Mirror 1 (failed)' not in msg,msg
next(i for i in data['items'] if 'mirror' in i)['suppressed']=True
control=out/'suppressed-control.solid'; control.write_text(json.dumps(data))
_,expected=export(control,'control-shell')
def volume(stl):
    # Signed tetrahedra from the facets actually written, independent of triangle order.
    assert len(stl)==84+50*struct.unpack_from('<I',stl,80)[0]
    return abs(math.fsum(ax*(by*cz-bz*cy)+ay*(bz*cx-bx*cz)+az*(bx*cy-by*cx)
        for nx,ny,nz,ax,ay,az,bx,by,bz,cx,cy,cz,attr in struct.iter_unpack('<12fH',stl[84:])))/6
assert abs(volume(without_mirror)-volume(expected))<.001
assert abs(volume(without_mirror)-19685.304)<1  # chord error of the exported round faces
print('ok   Mirror cut one of two holes; four later features built; STL matches the displayed shell',flush=True)

part=out/'groove.solid'
part.write_text(json.dumps(dict(format='solid-document',version=3,units='mm',next_id=2,items=[
    dict(id=1,name='Plate',shape=dict(type='box',width=60,height=10,depth=40),
         position=[0,0,0],rotation=[0,0,0],color=[138,160,186],visible=True)])))
with opened(part) as w:
    w.press('Plate'); w.press('Roll Back'); w.see('There is no body before Plate')
    w.press('Select'); w.top(); w.top_pick(-18,0); w.see('Selected: 1 face')
    w.press('Hole'); w.see('Created Hole 1'); w.press('Hole 1')
    w.top(); w.top_pick(30,0); w.see('Selected: 1 edge')
    w.press('Fillet'); w.see('Created Fillet 1'); w.press('Fillet 1')
    initial=w.save(part,lambda d:len(d['items'])==3)
    hole,fillet=initial['items'][1:]
    initial_volume=24000-math.pi*(hole['hole']['diameter']/2)**2*10-(1-math.pi/4)*fillet['fillet']['radius']**2*40
    w.volume(initial_volume)
    w.press('Hole 1'); w.see('Selected Hole 1'); w.press('Roll Back')
    w.see('Rolled back to before Hole 1'); w.see('Roll forward before exporting'); w.see('button "Fillet 1 (rolled back)"')
    w.volume(24000)
    w.frame('02-before-hole')
    w.press('Select'); w.top(); w.top_pick(0,0); w.see('Selected: 1 face')
    w.press('Sketch on Face'); w.press('Rectangle')
    x,y,ww,hh=w.rect('role=canvas'); w.click(x+ww/2,y+hh/2)
    w.field(0,'','16 6'); w.see('1 closed outline, area 96 mm2')
    w.press('Finish Sketch')
    w.press('Extrude Cut'); w.see('Cut 1 is Blind at 10 mm. Change End or Depth on the right')
    w.press('Extrude 1'); w.field(1,'10','2')
    w.press('Cut 1'); w.volume(24000-192)
    w.press('Undo'); w.volume(24000-960)
    w.press('Undo'); w.see('button "Plate"'); assert 'button "Cut 1"' not in w.ui()
    w.press('Redo'); w.see('button "Cut 1"')
    w.press('Redo'); w.press('Cut 1'); w.volume(24000-192)
    rolled=w.save(part,lambda d:len(d['items'])==6)
    assert 'rollback' not in json.dumps(rolled).lower()
    assert {i['name'] for i in rolled['items']}=={'Plate','Hole 1','Fillet 1','Sketch 1','Extrude 1','Cut 1'}
    w.press('Roll Forward'); w.volume(initial_volume-192)
    saved=w.save(part,lambda d:len(d['items'])==6)
    rows={i['name']:i for i in saved['items']}
    assert rows['Fillet 1']['fillet']['source']==hole['id']
    assert rows['Hole 1']['hole']['source']==rows['Cut 1']['id']
    assert rows['Cut 1']['combine']['inputs']==[1,rows['Extrude 1']['id']]
    for old in (hole,fillet): assert old['pick_names']==rows[old['name']]['pick_names']
    w.frame('03-groove-hole-fillet')
    w.press('Extrude 1'); w.press('Roll Back'); w.see('inside a tool')
    # A fresh edge pick on the intermediate body must survive rolling forward too.
    w.press('Hole 1'); w.press('Roll Back'); w.press('Select'); w.top(); w.top_pick(-30,0)
    w.see('Selected: 1 edge'); w.press('Chamfer'); w.see('Created Chamfer 1')
    w.press('Roll Forward')
    final=w.save(part,lambda d:len(d['items'])==7)
    chamfer=next(i for i in final['items'] if 'chamfer' in i)
    assert all(f['item']==1 for f in chamfer['pick_names'][0]['faces'])
    final_volume=initial_volume-192-.5*chamfer['chamfer']['size']**2*40
    w.volume(final_volume)
with opened(part) as w:
    w.press('Fillet 1'); w.volume(final_volume)
    assert '(rolled back)' not in w.ui() and '(failed)' not in w.ui()
    w.frame('04-reopened')
print('ok   groove inserted before named hole and round, undo/redo, fresh edge pick, base/tool refusals and reopen',flush=True)
PY
demo_passed
