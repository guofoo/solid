#!/bin/sh
# v0.18 Exchange. Check the release CLI without opening a window or a file panel.
# Usage: demos/v0.18.sh [output directory]
set -eu
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.18.XXXXXX")}
mkdir -p "$out"
SOLID_LOCK_DIR=$(mktemp -d "$(cd "$out" && pwd)/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
python3 -B - "$root" "$out" <<'PY'
import copy
import json
import os

HANG_SECONDS = int(os.environ["SOLID_TEST_HANG_SECONDS"])
from pathlib import Path
import subprocess
import sys

root,out=map(lambda p: Path(p).resolve(),sys.argv[1:])
app=Path(os.environ.get('SOLID_DEMO_BINARY',root/'target/release/solid'))
reader=root/'crates/engine/tests/step_readback/check.py'

def export(doc,name,success=True):
    target=out/(name+'.step')
    run=subprocess.run([app,'--export-step',target,doc],capture_output=True,text=True,
                       env=dict(os.environ,SOLID_ENGINE_TRACE='1'), timeout=HANG_SECONDS)
    trace=out/(name+'.log')
    trace.write_text(run.stdout+run.stderr)
    assert (run.returncode==0)==success,(run.returncode,trace.read_text())
    if success:
        subprocess.run([sys.executable,'-B',reader,target,'--trace',trace],check=True, timeout=HANG_SECONDS)
    return run.stdout if success else run.stderr

for stem,count in [('bracket',1),('flange',1),('plate',2),('handle-and-funnel',1)]:
    message=export(root/'samples'/(stem+'.solid'),stem)
    assert f'Exported {count} ' in message,message
    if stem=='handle-and-funnel':
        # each part left out is named as the tree names it, its reason saying which feature
        assert 'Left out Part 1: approximate: this sweep' in message and 'Part 2: approximate: a loft' in message,message
    print(message.strip(),flush=True)

def item(i,name,**data):
    return dict(id=i,name=name,position=[0]*3,rotation=[0]*3,color=[140]*3,visible=True,**data)

box=item(1,'Pilot',shape=dict(type='box',width=3,height=5,depth=7))
seed=dict(copy.deepcopy(box),id=2,name='Tooth')
row=item(3,'Long rack',pattern=dict(source=2,type='linear',axis='x',spacing=5,count=33))
hidden=dict(copy.deepcopy(box),id=4,name='Hidden',visible=False)
def save(stem,items):
    path=out/(stem+'.solid')
    path.write_text(json.dumps(dict(format='solid-document',version=10,units='mm',
                                    next_id=max(i['id'] for i in items)+1,items=items)))
    return path

mixed=save('mixed',[box,seed,row,hidden])
# the part left out is named as the tree names it (Part 2: Tooth and its Long rack)
why='Left out Part 2: approximate: more than 32 copies'
message=export(mixed,'mixed')
assert 'Exported 1 body to ' in message and why in message and 'Hidden' not in message,message
about=save('about',[seed,row,hidden])
why='Left out Part 1: approximate: more than 32 copies'
# A new directory per run leaves the no-file assertion meaningful on reruns.
import tempfile
with tempfile.TemporaryDirectory(dir=out) as temp:
    stem=str(Path(temp)/'refused')
    assert why in export(about,stem,False)
    assert not Path(stem+'.step').exists()
    target=Path(stem+'.step')
    target.write_bytes(b'previous output')
    assert why in export(about,stem,False) and target.read_bytes()==b'previous output'

# A failed intersection alongside a good root gives the same reason as its build.
left=dict(copy.deepcopy(box),id=5,name='Left')
right=dict(copy.deepcopy(box),id=6,name='Right',position=[20,0,0])
failed=item(7,'Empty intersection',combine=dict(mode='intersect',inputs=[5,6]))
message=export(save('failure',[box,left,right,failed]),'failure')
assert 'Exported 1 body to ' in message and 'Empty intersection' in message and 'share no volume' in message,message
print('ok   v0.18: four samples, exact and omitted roots, failed feature, and preservation of older output.')
PY
demo_passed
