import sys,os,re,json,time,subprocess,threading
from pathlib import Path
o=Path(os.environ['O']); pid=sys.argv[1]; os.environ['TMPDIR']=str(o/'tmp')
gate=int(Path('tools/gate/hang-seconds').read_text()); label='start'; samples=[]; stop=threading.Event()
def rc(*a):
    p=subprocess.run(['./target/release/solid-remote',pid,*a],text=True,capture_output=True,timeout=gate)
    if p.returncode: raise RuntimeError(a,p.stderr)
    return p.stdout
def press(name):
    t=rc('ui','act',f'q=role=button name="{name}"','press','wait=1')
    assert 'handled:' in t,(name,t)
def field(text,n=1):
    t=rc('ui','find','role=text_field',f'nth={n}')
    m=re.search(r'#(\w+) text_field ="([^"]*)"',t); assert m,t
    assert 'handled:' in rc('ui','type',f'node={m[1]}',f't={text}','from=0',f'to={len(m[2])}')
    rc('key','c=ReturnKey','wait=1')
def snapshot():
    b=rc('ui','find','role=button'); t=rc('ui','find','role=static_text')
    rows=[x for x in re.findall(r'button "([^"]+)"',b) if re.match(r'(?:Sketch|Union|Fillet|Chamfer|Extrude|Cut|Hole|Mirror|Part) \d+',x)]
    s=re.search(r'#17b static_text "([^"]*)"',t)
    if not s: s=re.search(r'static_text "([^"]+)" 11,\d+',t)
    return (s[1] if s else 'unknown',rows)
def monitor():
    with (o/f'status-{pid}.jsonl').open('w') as f:
        while not stop.is_set():
            k=label; s=snapshot()
            if not samples or (k,s)!=samples[-1]:
                samples.append((k,s));f.write(json.dumps([k,s])+'\n');f.flush()
def until(pred,what):
    end=time.monotonic()+gate
    while time.monotonic() < end:
        s=snapshot()
        if pred(*s): return s
    raise AssertionError((what,s))
def quiet(s,r):
    return len(r)>7 and not any('checking' in x or 'building' in x for x in r)
def settled(*names):
    return until(lambda s,r:quiet(s,r) and set(n+' (failed)' for n in names)=={x for x in r if '(failed)' in x} and (not names or ('left out' in s or 'failed' in s)),f'settle {names}')
def save():
    press('Save')
    until(lambda s,r:'Saved' in s,'saved')
t=threading.Thread(target=monitor);t.start()
try:
    if len(sys.argv)>2:
        label='first';press('Fillet 1');field('50');settled('Fillet 1')
    else:
        label='middle';field('15');settled('Chamfer 1')
        label='two';press('Fillet 1');field('50');settled('Chamfer 1','Fillet 1')
        label='last';press('Chamfer 1 (failed)');field('1');settled('Fillet 1')
        label='reset';press('Fillet 1 (failed)');field('1');settled()
        label='undo';press('Chamfer 1');field('15');press('Undo');settled()
        label='second value';field('15');field('1');settled()
        label='rebuild';field('15');rc('key','c=KeyB','m=control','wait=1');settled('Chamfer 1')
        label='suppress';field('1');settled();field('15')
        tree=rc('ui'); (o/'pre-suppress.ui').write_text(tree)
        row=next((line for line in tree.splitlines() if 'check_box' in line and 'Suppressed' in line),None)
        if row: rc('ui','act','node='+re.search(r'#(\w+)',row)[1],'toggle','wait=1')
        else:
            m=re.search(r'static_text "Suppressed" (\d+),(\d+)',tree)
            if m: rc('click',f'x={int(m[1])-12}',f'y={int(m[2])+8}','wait=1')
        (o/'post-suppress.ui').write_text(rc('ui'))
        label='rollback';press('Roll Back')
        (o/'after-rollback.ui').write_text(rc('ui'))
    print('last',snapshot(),flush=True)
finally:
    stop.set();t.join()
