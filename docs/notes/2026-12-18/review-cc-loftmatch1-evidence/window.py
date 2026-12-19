import os,sys,time,pathlib,subprocess,re,shutil,hashlib
P=pathlib.Path
root=P(os.environ['REVIEW'])
tree=P(os.environ['TREE'])
hang=int((tree/'tools/gate/hang-seconds').read_text())
name,version,part=sys.argv[1:4]
binpath=(tree if version!='main' else root/'copy')/'target/release'
directory=root/name
directory.mkdir()
for folder in ['data','locks']:(directory/folder).mkdir()
path=directory/'part.solid'
shutil.copyfile(root/'parts'/(part+'.solid'),path)
def digest(stage):
 print(stage,path.stat().st_mtime_ns,hashlib.sha256(path.read_bytes()).hexdigest(),flush=True)
digest('before')
env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(directory/'data'),SOLID_LOCK_DIR=str(directory/'locks'),SOLID_ENGINE_TRACE='1')
if version=='mesh':env['SOLID_ENGINE']='mesh'
with (directory/'app.log').open('w') as sink:
 app=subprocess.Popen([binpath/'solid','--remote',path],env=env,stdout=sink,stderr=sink)
 print('started',app.pid,flush=True)
 def remote(*args):
    r=subprocess.run([binpath/'solid-remote',str(app.pid),*args],capture_output=True,text=True,timeout=hang)
    return r.stdout
 def observe(what,check):
    deadline=time.monotonic()+hang
    while True:
        assert app.poll() is None
        ui=remote('ui')
        if check(ui):return ui
        if time.monotonic()>=deadline:raise RuntimeError(what,ui)
 def press(label):
    print(label,remote('ui','act','q=role=button name="'+label+'"','press','wait=1'),flush=True)
 try:
    ui=observe('3D view',lambda u:'3D view' in u)
    (directory/'open.txt').write_text(ui)
    if 'button "Loft 1"' in ui and not 'text_field ="Loft 1"' in ui and '-' not in part:press('Loft 1')
    elif 'button "Part 1"' in ui:press('Part 1')
    ui=observe('settled Properties volume or failed feature',lambda u:('mm3' in u or '(failed)' in u) and 'checking exact geometry' not in u and 'Building' not in u)
    (directory/'settled.txt').write_text(ui)
    print([s for s in ui.splitlines() if 'mm3' in s or 'failed' in s or 'approximate' in s or 'gone' in s],flush=True)
    print(remote('grab','out='+str(directory/'frame.png')),flush=True)
    digest('open')
    if len(sys.argv)>4 and sys.argv[4]=='save':
        assert path.is_file() and 'button "Save"' in ui
        press('Save')
        ui=observe('saved path',lambda u:'Saved ' in u)
        (directory/'saved.txt').write_text(ui)
        digest('saved')
 finally:
    if app.poll() is None:
        print('quit',app.pid,remote('quit'),flush=True)
        app.wait(timeout=hang)
    print('exit',app.returncode,'pgrep',subprocess.run(['/usr/bin/pgrep','-x','solid'],text=True,capture_output=True).stdout.split().count(str(app.pid)),flush=True)
