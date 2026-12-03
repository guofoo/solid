import os,sys,json,re,time,subprocess,shutil,contextlib,fcntl
from pathlib import Path
root=Path.cwd(); out=Path(os.environ['OUT_DIR']); app=root/'target/release/solid'; remote=app.with_name('solid-remote')
HANG_SECONDS=int((root/'tools/gate/hang-seconds').read_text())
env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',MAKEPAD_WINDOW='1320x820@1',SOLID_DATA_DIR=str(out/'data'),SOLID_LOCK_DIR=str(out/'locks'))
src=(root/'demos/v0.31.sh').read_text()
exec(src[src.index('def wait('):src.index('def item(')].replace('time.sleep(.06)','pass'))
def fields(w):return [s for s in w.ui().splitlines() if 'text_field' in s or 'Circular Pattern' in s or 'mm3' in s or 'geometry' in s]
def pattern_row(w):
 t=wait(w.ui,lambda t:re.search(r'button "[^"]*Circular Pattern 1[^"]*"',t), 'pattern row');w.press(re.search(r'button "([^"]*Circular Pattern 1[^"]*)"',t)[1])

