import json, os, re, subprocess, time, sys
R='/Users/edwardtan/git/solid-new/.worktrees/tester/target/release/solid-remote'; P=os.environ['P']
F='/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/tester8/parts/plate.solid'
def rc(*a): return subprocess.run([R,P,*a],capture_output=True,text=True).stdout
def typ(v):
    node=rc('ui','find','role=text_field','nth=1')
    m=re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?',node)
    rc('ui','type',f'node={m[1]}',f't={v}','from=0',f'to={len(m[2] or "")}')
    rc('key','c=ReturnKey')
trials=[('Chamfer 1','1.5','1'),('Hole 1','7','6.5'),('Extrude 1','7','8'),('Chamfer 1','0.5','1.2'),('Hole 1','5','6'),
        ('Extrude 1','6','7'),('Chamfer 1','2','1'),('Hole 1','8','6'),('Extrude 1','9','6'),('Chamfer 1','1.4','1.1')]
for name,mid,fin in trials:
    rc('ui','act',f'q=role=button name="{name}"','press','wait=1')
    typ(mid); typ(fin)
    busy='checking' in rc('ui')
    rc('ui','act','q=role=button name="Save"','press','wait=1')
    t0=time.time()
    while 'Saved' not in rc('ui','find','role=static_text','q=role=static_text name~="Saved"') and time.time()-t0<20:
        time.sleep(.3)
    d=json.load(open(F))
    it=next(i for i in d['items'] if i['name']==name)
    body={k:v for k,v in it.items() if k not in ('position','rotation','color','visible','name','id')}
    shown=re.search(r'text_field ="([^"]*)"', rc('ui','find','role=text_field','nth=1'))
    print(name, mid, '->', fin, '| busy at save:', busy, '| field:', shown and shown[1], '| file:', json.dumps(body)[:160])
