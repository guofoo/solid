from design import *
def run(t):
    p=WORK/(t+'.solid');step=WORK/(t+'.step');stl=WORK/(t+'-from-step.stl');read=WORK/(t+'-imported.solid')
    env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(OUT/'data'),SOLID_LOCK_DIR=str(OUT/'locks'))
    for a in ([APP,'--export-step',step,p],[APP,'--export-stl',stl,step]):
        r=subprocess.run(a,text=True,capture_output=True,cwd=ROOT,timeout=HANG,env=env);print('CLI',a[1:],r.returncode,r.stdout,r.stderr,flush=True);r.check_returncode()
    shutil.copy(step,read)
    with opened(read,t+'-imported') as w:
        w.until('STEP body available',lambda:'Imported 1 body' in (w.status() or '') or any(b.startswith('Part 1') for b in w.buttons()));print('IMPORT',w.status(),w.buttons()[-8:]);
        v(w,w.buttons()[-1]);w.press('Iso');w.press('Fit');snapframe(w,t+'-step')
if __name__=='__main__':
    for t in sys.argv[1:]:wrap(run,t)

