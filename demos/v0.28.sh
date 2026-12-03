#!/bin/sh
# A chronological tour, using menu and label hit rectangles from the running window.
set -eu
unset SOLID_DATA_DIR
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.28.XXXXXX")}
mkdir -p "$out"
SOLID_LOCK_DIR=$(mktemp -d "$(cd "$out" && pwd)/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
python3 - "$root" "$out" <<'PY'
import contextlib, json, math, os, re, struct, subprocess, sys, time, zlib
from pathlib import Path

HANG_SECONDS = int(os.environ["SOLID_TEST_HANG_SECONDS"])

root,out=map(lambda p:Path(p).resolve(),sys.argv[1:])
app,remote=(root/'target/release'/n for n in ('solid','solid-remote'))

def wait(read,accept,what):
    end=time.monotonic() + HANG_SECONDS
    while time.monotonic()<end:
        try:
            value=read()
        except subprocess.TimeoutExpired as error:
            # All readers here are queries. Leave actions single-shot.
            value=f'query timed out after {error.timeout}s'
        else:
            if accept(value): return value
        time.sleep(.08)
    raise AssertionError(f'{what}: {str(value)[-2300:]}')

class Window:
    def rc(self,*args):
        return subprocess.run([remote,str(self.proc.pid),*args],text=True,capture_output=True,timeout=HANG_SECONDS).stdout
    def ui(self): return self.rc('ui')
    def see(self,text): return wait(self.ui,lambda ui:text in ui,text)
    def rect(self,role,name=''):
        query=f'role={role}'+(f' name="{name}"' if name else '')
        def find():
            reply=self.rc('ui','find','q='+query)
            m=re.search(r'(\d+(?:\.\d+)?),(\d+(?:\.\d+)?) (\d+(?:\.\d+)?)x(\d+(?:\.\d+)?)',reply)
            if m:return tuple(map(float,m.groups()))
        return wait(find,bool,query)
    def press(self,name):
        self.see(f'button "{name}"')
        assert 'handled:' in self.rc('ui','act',f'q=role=button name="{name}"','press','wait=1'),name
    def pointer(self,kind,x,y,button=0):
        self.rc('mouse','k='+kind,f'x={round(x)}',f'y={round(y)}',f'b={button}','wait=1')
    def click(self,x,y,button=0):
        self.pointer('move',x,y,button);self.pointer('click',x,y,button)
    def centre(self,role='canvas',name=''):
        x,y,w,h=self.rect(role,name);return x+w/2,y+h/2
    def menu(self,point,entries,choice,frame):
        self.click(*point,1)
        for entry in entries:self.see(f'menu_item "{entry}"')
        self.frame(frame)
        self.click(*self.centre('menu_item',choice))
        wait(self.ui,lambda t:' menu_item "' not in t,'menu closed after '+choice)
    def field(self,n,before,after):
        def current():
            return re.search(r'#([\da-f]+) text_field(?: ="([^"]*)")?',self.rc('ui','find','role=text_field',f'nth={n}'))
        m=wait(current,lambda m:m and (m[2] or '')==before,f'field {n} must read {before!r}')
        assert 'handled:' in self.rc('ui','type','node='+m[1],'t='+after,'from=0',f"to={len(before.encode('utf-8'))}")
        self.rc('key','c=ReturnKey','wait=1')
    def tree(self,*wanted):
        def rows():
            ui=self.ui().split(' list ',1)[-1].splitlines()[1:]
            result=[]
            for line in ui:
                if not line.startswith('    '):break
                m=re.search(r'button "([^"]+)" [^ ]+ (\d+),',line)
                if m: result.append('>'*round((int(m[2])-54)/16)+m[1])
            return result
        return wait(rows,lambda rs:rs==list(wanted),wanted)
    def frame(self,name):
        path=out/(name+'.png')
        self.rc('grab','out='+str(path))
        assert path.stat().st_size>2000
        return path
    def row_colour(self,path,name):
        # Sample the left edge of the painted row, clear of its text, chip and checkbox.
        x,y=self.centre('button',name)
        data=path.read_bytes();pos=8;chunks=[]
        while pos<len(data):
            size,tag=struct.unpack_from('>I4s',data,pos);chunk=data[pos+8:pos+8+size];pos+=size+12
            if tag==b'IHDR':width,height,depth,kind,_,_,interlace=struct.unpack('>IIBBBBB',chunk)
            if tag==b'IDAT':chunks.append(chunk)
        assert depth==8 and kind in (2,6) and not interlace
        channels=3 if kind==2 else 4
        scale=width/1320
        column=round(3*scale)*channels
        raw=zlib.decompress(b''.join(chunks));stride=width*channels+1
        prior=bytearray(column+channels)
        for iy in range(round(y*scale)+1):
            off=iy*stride;mode=raw[off];row=bytearray(raw[off+1:off+1+len(prior)])
            for i in range(len(row)):
                a=row[i-channels] if i>=channels else 0
                b=prior[i];c=prior[i-channels] if i>=channels else 0
                p=a+b-c
                row[i]=(row[i]+(0,a,b,(a+b)//2,min((a,b,c),key=lambda v:abs(v-p)))[mode])&255
            prior=row
        return tuple(prior[column:column+3])
    def volume(self,want):
        def measure():
            ui=self.ui();m=re.search(r'volume ([\d.]+) mm3',ui)
            if m and 'checking exact geometry' not in ui and 'updating...' not in ui:return float(m[1])
        return wait(measure,lambda v:v is not None and abs(v-want)<.004,'exact volume '+str(want))
    def top(self):self.press('Top');self.press('Fit')

@contextlib.contextmanager
def window(path):
    w=Window()
    with (out/(path.stem+'.log')).open('a') as log:
        w.proc=subprocess.Popen([app,'--remote',path],stdout=log,stderr=log,env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1'))
        try:
            w.see('button "Select"');yield w
        finally:
            if w.proc.poll() is None:
                w.rc('quit');w.proc.wait(timeout=HANG_SECONDS)
            assert w.proc.poll() is not None

def fixture(path,items,version):
    path.write_text(json.dumps(dict(format='solid-document',version=version,units='mm',items=items,next_id=len(items)+1)))

part=out/'mount.solid'
fixture(part,[],1)
base=['Mount','>Extrude 1','>>Sketch 1']
cut=['>Cut 1','>>Extrude 2','>>>Sketch 2']
with window(part) as w:
    w.press('Sketch Top');w.tree('Sketch 1');w.press('Rectangle')
    w.click(*w.centre());w.field(0,'','60 40');w.see('area 2400 mm2');w.press('Finish Sketch');w.tree('Sketch 1')
    w.press('Extrude');w.tree('Part 1',*base[1:]);w.volume(24000)
    w.menu(w.centre('button','Part 1'),['Rename','Hide','Delete'],'Rename','01-heading-menu')
    w.field(0,'Part 1','Mount');w.tree(*base)
    w.top()
    x,y=w.centre()
    w.click(x,y);w.see('Picked: 1 face');w.frame('02-face-and-owner')
    time.sleep(.55)
    w.pointer('dblclick',x,y)
    w.see('Click a dimension to edit it')
    w.frame('03-boss-dimensions')
    w.click(*w.centre('button','Depth 10 mm'))
    w.field(1,'10','12');w.volume(28800);w.see('button "Depth 12 mm"')
    w.rc('key','c=Escape','wait=1')
    wait(w.ui,lambda ui:'button "Depth 12 mm"' not in ui,'Escape closes dimensions')
    # At the middle of the boss the picker lists both faces, including the hidden one.
    w.click(x,y,1);w.click(*w.centre('menu_item','Select Other'))
    ui=w.see('menu_item "2. Flat face')
    faces=re.findall(r'menu_item "([12]\. Flat face[^"]+)"',ui)
    assert len(faces)==2 and faces[0]!=faces[1],faces
    assert w.rect('menu_item',max(faces,key=len))[2]>250,'Select Other clips the face names'
    w.rc('key','c=Escape','wait=1')
    wait(w.ui,lambda ui:' menu_item "' not in ui,'Escape closes Select Other')
    w.menu((x,y),['Sketch on Face','Hole','Shell','Plane','Measure','Delete this feature','Hide the part'],'Sketch on Face','04-face-menu')
    w.press('Circle');w.click(*w.centre());w.field(0,'','4');w.see('1 closed outline')
    w.press('Finish Sketch');w.tree(*base,'Sketch 2')
    w.press('Extrude Cut');w.tree(*base,*cut);w.volume(28800-math.pi*4*10)
    w.top();x,y=w.centre()
    w.click(x-70,y+15)
    w.see('Picked: 1 face')
    pic=w.frame('04b-stock-face-in-cut')
    assert w.row_colour(pic,'Extrude 1')==(214,228,251)
    assert w.row_colour(pic,'Cut 1')!=(214,228,251)
    _,_,width,height=w.rect('canvas')
    span=math.hypot(60,12,40)
    scale=height*math.cos(math.radians(16))/(1.08*span)
    w.menu((x+30*scale,y),['Fillet','Chamfer','Linear Pattern along this edge','Measure'],'Fillet','05-edge-menu')
    w.tree(*base,*cut,'>Fillet 1');w.see('Created Fillet 1')
    w.menu(w.centre('button','Fillet 1'),['Roll Back','Suppress','Rename','Delete','Hide'],'Roll Back','06-feature-menu')
    w.tree(*base,*cut,'>Fillet 1 (rolled back)');w.see('Rolled back to before Fillet 1');w.frame('07-rollback-bar')
    w.press('Roll Forward');w.tree(*base,*cut,'>Fillet 1')
    vx,vy,vw,vh=w.rect('canvas');empty=(vx+20,vy+20)
    w.click(*empty,1);w.see('menu_item "Perspective"')
    w.rc('key','c=Escape','wait=1')
    wait(w.ui,lambda ui:' menu_item "' not in ui,'Escape closes the menu')
    w.click(*empty,1);w.see('menu_item "Perspective"')
    w.click(vx+vw-15,vy+15)
    wait(w.ui,lambda ui:' menu_item "' not in ui,'a click elsewhere closes the menu')
    w.menu(empty,['Fit','Top','Front','Iso','Perspective'],'Iso','08-empty-menu')
    w.see('Isometric view')
    w.pointer('down',*empty,1);w.pointer('move',empty[0]+60,empty[1]+15,1);w.pointer('up',empty[0]+60,empty[1]+15,1)
    w.see('Panned view');assert ' menu_item "' not in w.ui()
    w.press('Box');w.tree(*base,*cut,'>Fillet 1','Part 2','>Box 1')
    w.press('Select');w.top()
    # The new Box lies to the right of the first part. Confirm its face before using it.
    for dx in (.27,.22,.30,.16):
        x,y=w.centre();w.click(x+dx*vw,y)
        if 'Flat face of Box 1' in w.ui(): break
    w.see('Flat face of Box 1')
    w.press('Shell');w.see('Created Shell 1')
    w.tree(*base,*cut,'>Fillet 1','Part 2','>Box 1','>Shell 1')
    w.press('Sketch 1');w.press('Edit Sketch');w.press('Pick')
    w.rc('key','c=KeyF','wait=1')
    w.click(vx+.37*vw,vy+.323*vh)
    w.see('60 mm');w.press('Length 1 = 60 mm');w.field(2,'60','64');w.see('area 2560 mm2')
    w.press('Finish Sketch')
    w.tree(*base,*cut,'>Fillet 1','Part 2','>Box 1','>Shell 1')
    # A row double-click exposes the absorbed driving constraint without entering the sketch.
    rx,ry=w.centre('button','Extrude 1')
    w.pointer('dblclick',rx,ry)
    # Depth was hit by its painted bounds above. Use the sketch label's accessible action here.
    w.press('64');w.field(1,'64','62')
    w.see('button "62"');w.frame('09a-sketch-dimension')
    w.rc('key','c=Escape','wait=1')
    w.press('Section');w.see('Section on');w.press('Section');w.see('Section off')
    w.press('Top');w.press('Fit');w.press('Measure')
    w.click(vx+.31*vw,vy+.40*vh);w.see('Pick the second point to measure')
    w.click(vx+.37*vw,vy+.43*vh);w.see('the top of Extrude 1 to the top of Extrude 1: 0 mm. Face angle 0°')
    w.press('Select')
    w.press('Save');w.see(f'Saved {part}')
    data=json.loads(part.read_text());assert any(i.get('part_name')=='Mount' for i in data['items'])
with window(part) as w:
    w.tree(*base,*cut,'>Fillet 1','Part 2','>Box 1','>Shell 1')
    w.press('Mount');w.see('Mount position (mm)');w.press('Fit');w.frame('09-reopened')
print('ok  chronological tour, rename, owner pick, depth edit, four menus, pan, rollback and reopen',flush=True)

deep=out/'twelve.solid'
def item(i,name,**recipe):
    return dict(id=i,name=name,position=[0,0,0],rotation=[0,0,0],color=[184,163,124],visible=True,**recipe)
items=[item(1,'Plate',shape=dict(type='box',width=110,height=8,depth=30))]
for i in range(1,12):
    items.append(item(i+1,f'Hole {i}',hole=dict(source=i,diameter=3,depth=None,at=dict(point=[-50+(i-1)*10,4,0],normal=[0,1,0])),suppressed=False))
fixture(deep,items,4)
with window(deep) as w:
    w.tree('Part 1','>Plate',*(f'>Hole {i}' for i in range(1,12)))
    w.press('Hole 11');w.volume(110*30*8-11*math.pi*1.5**2*8)
    w.press('Top');w.press('Fit');w.frame('10-twelve-features')
# An imported part already has a product name but has no native feature rows.
gauge=out/'gauge.solid'
product="Gauge 'A' Ø😀"
step=(root/'crates/engine/tests/step_fixtures/inch-tetrahedron.stp').read_text()
fixture(gauge,[item(1,product,imported_step=step)],24)
with window(gauge) as w:
    w.tree(product)
    w.menu(w.centre('button',product),['Rename','Delete','Hide'],'Rename','11-imported-menu')
    w.field(0,product,'Reference gauge');w.tree('Reference gauge')
    w.press('Save');w.see(f'Saved {gauge}')
with window(gauge) as w:
    w.tree('Reference gauge');w.press('Reference gauge');w.see('Reference gauge position (mm)')
    w.press('Fit');w.frame('12-imported-heading')
print('PASS v0.28',flush=True)
PY
demo_passed
