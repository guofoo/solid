import sys,subprocess,re,time,json,os
from pathlib import Path
out=Path(__file__).resolve().parents[1]
root=Path('/Users/edwardtan/git/solid-new/.worktrees/reviewB')
remote=Path(os.environ.get('REVIEW_BIN',str(root/'target/release')))/'solid-remote'
hang=int((root/'tools/gate/hang-seconds').read_text())
pid=sys.argv[1]
def rc(*args):
    return subprocess.check_output([remote,pid,*args],text=True,timeout=hang)
def ui(): return rc('ui')
def status():
    tree=ui()
    print('\n'.join(l.strip() for l in tree.splitlines() if '#1cc ' in l or ('static_text' in l and any(t in l for t in ['closed outline','fully constrained','Fully constrained','nder-constrained','volume ','cannot','overlap','open at']))),flush=True)
    return tree
def press(b):
    reply=rc('ui','act',f'q=role=button name="{b}"','press','wait=1'); assert 'handled:' in reply,(b,reply)
def field(n,v):
    node=rc('ui','find','role=text_field',f'nth={n}')
    m=re.search(r'#([0-9a-f]+) text_field(?: ="([^"]*)")?',node); assert m,node
    rc('ui','type',f'node={m[1]}',f't={v}','from=0',f'to={len(m[2] or "")}')
    key('ReturnKey')
def key(k): rc('key','c='+k,'wait=1')
def click(x,y,shift=False):
    a=('x='+str(round(x)),'y='+str(round(y)))
    rc('mouse','k=move',*a,'wait=1'); rc('mouse','k=click',*a,'shift='+str(int(shift)),'wait=1')
def point(x,y,shift=False):
    node=rc('ui','find','role=canvas'); a,b,w,h=map(int,re.search(r'(\d+),(\d+) (\d+)x(\d+)',node).groups())
    scale=min(w,h)/200
    click(a+w/2+x*scale,b+h/2-y*scale,shift)
def waitfor(f,desc):
    end=time.monotonic()+hang
    while time.monotonic()<end:
        tree=ui()
        if f(tree): return tree
    raise RuntimeError('waiting for '+desc+'\n'+tree)
def snap(label): (out/(label+'.ui')).write_text(ui())
def save(file,label):
    press('Save'); waitfor(lambda t: 'Saved '+str(out/file) in t,'Save '+file)
    (out/(label+'.solid')).write_bytes((out/file).read_bytes())
def quit(): print(rc('quit'))
if __name__=='__main__': exec(sys.argv[2])
