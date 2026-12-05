#!/bin/sh
# Open the Exact fixtures on the hidden GPU window. Check the engine reading and
# the visible reading independently, and finish the other cases if a label is wrong.
set -eu
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.6.XXXXXX")}
mkdir -p "$out"
SOLID_LOCK_DIR=$(mktemp -d "$(cd "$out" && pwd)/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
python3 - "$root" "$out" <<'PY'
import collections
import json
import os
from pathlib import Path
import re
import struct
import subprocess
import sys
import time

HANG_SECONDS = int(os.environ["SOLID_TEST_HANG_SECONDS"])

root, out = map(lambda p: Path(p).resolve(), sys.argv[1:])
app = root / 'target/release/solid'
remote = app.with_name('solid-remote')
display_failures = []

def item(i, name, **geometry):
    return dict(id=i, name=name, position=[0.,0.,0.], rotation=[0.,0.,0.],
                color=[138,160,186], visible=True, **geometry)

def document(name, items, version=4):
    path = out / (name+'.solid')
    path.write_text(json.dumps(dict(format='solid-document',version=version,units='mm',
                                    next_id=len(items)+1,items=items)))
    return path

def sample_roots(file):
    items = json.loads(file.read_text())['items']
    children = set()
    for item in items:
        for feature in ['combine','pattern','mirror','hole','fillet','chamfer','shell','loft','sweep','revolve','extrude']:
            fields = item.get(feature,{})
            children.update(fields.get('inputs',[]))
            children.update(fields.get('sections',[]))
            children.update(fields[k] for k in ['sketch','source','profile','path'] if k in fields)
    return [i['name'] for i in items if i['id'] not in children and i['visible'] and 'sketch' not in i]

def window(file, label, expected, selection=None, text=None, mesh=False, exact_roots=None):
    env = dict(os.environ, MAKEPAD_HIDE_WINDOWS='1', SOLID_ENGINE_TRACE='1')
    if mesh:
        env['SOLID_ENGINE']='mesh'
    else:
        env.pop('SOLID_ENGINE',None)
    log = out/(label+'.log')
    with log.open('w') as sink:
        proc = subprocess.Popen([app,'--remote',file],env=env,stdout=sink,stderr=sink)
        def rc(*args):
            return subprocess.run([remote,str(proc.pid),*args],capture_output=True,text=True,timeout=HANG_SECONDS)
        try:
            end = time.monotonic() + HANG_SECONDS
            while time.monotonic()<end:
                data = log.read_text()
                if proc.poll() is not None:
                    raise RuntimeError(f'{label} exited: {data[-1000:]}')
                if re.search(expected,data) and '[makepad-remote] pid=' in data:
                    ui = rc('ui')
                    if ui.returncode==0 and 'button' in ui.stdout:
                        break
                time.sleep(.1)
            else:
                raise RuntimeError(f'{label} missing {expected}: {data[-1000:]}')
            names = [selection] if selection else sample_roots(file)
            for name in names:
                result=rc('ui','act',f'q=role=button name="{name}"','press','wait=1')
                assert 'handled:' in result.stdout, (name,result)
                end = time.monotonic() + HANG_SECONDS
                while time.monotonic() < end:
                    ui=rc('ui').stdout
                    if 'mm2, centre (' in ui and 'checking exact geometry' not in ui:
                        break
                    time.sleep(.1)
                else:
                    raise RuntimeError(f'{label}: {name} has no finished mass properties')
                if exact_roots is not None:
                    expected_kind = 'mm, volume ' if name in exact_roots else 'mm, about '
                    assert expected_kind in ui, f'{label}: {name} should show {expected_kind!r}: {ui}'
                if text is not None and text not in ui:
                    actual=next((line.strip() for line in ui.splitlines() if 'mm3' in line), 'no volume label')
                    display_failures.append(f'{label} should show {text!r}. Window reported {actual}')
            rc('key','c=KeyF','wait=1')
            assert '(failed)' not in ui,label
            rc('grab','out='+str(out/(label+'.png'))).check_returncode()
            print('ok  ',label,flush=True)
        finally:
            if proc.poll() is None:
                rc('quit').check_returncode()
                proc.wait(timeout=HANG_SECONDS)
            assert proc.poll() is not None

cylinder = document('cylinder',[item(1,'Cylinder 1',shape=dict(type='cylinder',radius=3.,height=20.))])
box = item(1,'Box 1',shape=dict(type='box',width=20.,height=12.,depth=16.))
rounded = document('fillet',[box,item(2,'Fillet 1',fillet=dict(source=1,radius=1.,edges=[]),suppressed=False)])
shell = document('shell',[box,item(2,'Shell 1',shell=dict(source=1,thickness=1.,open=dict(point=[0.,6.,0.],normal=[0.,1.,0.])),suppressed=False)])
def sketch(outlines):
    return item(1,'Sketch 1',sketch=dict(plane='xy',outlines=outlines))
def rect(center,size):
    return dict(id=1,type='rect',center=center,size=size)
plate=document('edge-hole',[sketch([rect([0.,0.],[10.,10.]),dict(id=2,type='circle',center=[5.,0.],radius=2.)]),
                            item(2,'Extrude 1',extrude=dict(sketch=1,height=3.,both=False))],3)
ring=document('ring',[sketch([rect([3.5,3.],[3.,6.])]),item(2,'Revolve 1',revolve=dict(sketch=1,angle=360.))],3)
window(cylinder,'cylinder',r'exact volume=565\.487 ','Cylinder 1','565.487 mm3')
window(rounded,'fillet',r'exact volume=3800\.136 ','Fillet 1','3800.136 mm3')
window(shell,'shell',r'exact volume=1068\.000 ','Shell 1','1068 mm3')
window(plate,'edge-hole',r'exact volume=281\.150 ','Extrude 1')
window(ring,'ring',r'exact volume=395\.841 ','Revolve 1')
exact_samples = {
    'bracket': {'Chamfer 1'}, 'flange': {'Union 1'}, 'plate': {'Union 1'},
    'handle-and-funnel': {'Extrude 1'},
}
for sample in sorted((root/'samples').glob('*.solid')):
    window(sample,sample.stem,r'\[solid-engine\] (mesh|exact) volume=',exact_roots=exact_samples[sample.stem])

stl=out/'cylinder.stl'
subprocess.run([app,'--export-stl',stl,cylinder],check=True, timeout=HANG_SECONDS)
data=stl.read_bytes()
count,=struct.unpack_from('<I',data,80)
assert count>0 and len(data)==84+50*count
uses=collections.Counter()
for i in range(count):
    vertices=[struct.unpack_from('<3f',data,96+50*i+12*j) for j in range(3)]
    for a,b in zip(vertices,vertices[1:]+vertices[:1]):
        assert a!=b
        uses[a,b]+=1
assert all(n==1 and uses[b,a]==1 for (a,b),n in uses.items())
# Since v0.34.1 a body whose facets are cut evenly keeps its estimate to the tenth: the cylinder
# from triangles reads "about 565.5 mm3" (true 565.487; it read "about 565" under the wider bound).
window(cylinder,'mesh-cylinder',r'mesh volume=564\.769 ','Cylinder 1','565.5 mm3',mesh=True)
if display_failures:
    raise SystemExit('FAIL on the window\n'+'\n'.join(display_failures))
PY
demo_passed
