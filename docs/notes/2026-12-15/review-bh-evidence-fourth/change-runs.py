from pathlib import Path
import os,sys,subprocess,shutil,contextlib
s=Path(os.environ['S'])
w=Path(os.environ['W'])
os.chdir(s/'private')
def call(*args):subprocess.run(args,check=True)
def timed(name,*args):
    return subprocess.run(['bash',s/'time-run',name,*args]).returncode
@contextlib.contextmanager
def change(n):
    src=s/(n+'.diff')
    names=[p[6:] for p in src.read_text().splitlines() if p.startswith('--- a/')]
    before={p:Path(p).read_bytes() for p in names}
    print('apply',n,names,flush=True)
    call('git','apply',src)
    try:yield
    finally:
        call('git','apply','-R',src)
        for k,v in before.items():assert Path(k).read_bytes()==v
        print('reversed',n,flush=True)
def diag(label):
    if timed(label,'cargo','build','--release','--offline','-p','solid')==0:
        folder=s/label
        folder.mkdir(exist_ok=True)
        shutil.copy2('target/release/solid',folder/'solid')
        shutil.copy2(w/'target/release/solid-remote',folder/'solid-remote')
tests=['cargo','test','--release','--offline','-p','solid','--bin','solid','--']
names=sys.argv[1:]
if 'held' in names:
    i=names.index('held')
    names[i:i]=['held-inner','held-entry']
for name in names:
    if name=='main':
        os.chdir(s/'main')
        timed('main-build','cargo','build','--release','--offline','-p','solid','-p','solid-remote-client')
        os.chdir(s/'private')
        continue
    if name=='instrument':
        with change('instrument'):
            diag('probe')
            with change('replay'):diag('probe-out')
        continue
    with change(name):
        if name=='count':
            timed(name,*tests,'edit_gate::tests::doubles::','edit_gate::tests::entries::a_refused_click','--nocapture')
            timed('count-view','cargo','test','--release','--offline','-p','solid-viewport','--','a_forgotten_press_is_not_a_tap','--nocapture')
        elif name=='order':
            timed(name,*tests,'fields::tests::size::','--nocapture')
        else:timed(name,*tests,'edit_gate::tests::doors::','tests::sources::every_caller_of_commit_fields','tests::sources::every_place_that_applies','--nocapture')
    for f in ('app/src','crates/viewport/src','crates/model/src'):call('diff','-qr',f,w/f)
