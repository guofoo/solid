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
    with (o/f'status-extra-{pid}.jsonl').open('w') as f:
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
def write_size(text):
    t=rc('ui','find','role=text_field','nth=1')
    m=re.search(r'#(\w+) text_field ="([^"]*)"',t)
    reply=rc('ui','type',f'node={m[1]}',f't={text}','from=0',f'to={len(m[2])}')
    print(label,'requested',text,'before',m[2], 'reply',reply.strip(),flush=True)
    print('return',rc('key','c=ReturnKey','wait=1'),flush=True)
def suppress():
    print(rc('ui','act','q=role=check_box name="Suppressed"','toggle','wait=1'),flush=True)
t=threading.Thread(target=monitor);t.start()
try:
    label='restore';write_size('1');settled()
    for i in range(5):
        label=f'burst {i}';write_size('15');write_size('2')
        def ended(s,r):
            return quiet(s,r) and (('Size 2 mm' in s) or ('15 mm' in s and 'left out' in s))
        ans=until(ended,'round or rejection');print(label,ans,flush=True)
        press('Save');until(lambda s,r:'Saved ' in s,'named file saved')
        j=json.loads((o/'bracket.solid').read_text())
        print('saved chamfer',[(it['name'],it['chamfer']) for it in j['items'] if 'chamfer' in it],flush=True)
        write_size('1');settled()
    label='rebuild';write_size('15');print(rc('key','c=KeyB','control=1','wait=1'),flush=True)
    settled('Chamfer 1')
    label='suppress';write_size('1');settled();write_size('15');suppress()
    until(lambda s,r:quiet(s,r) and any('Chamfer 1' in x and 'suppress' in x for x in r),'suppressed')
    label='unsuppress and rollback';suppress();press('Roll Back')
    until(lambda s,r:quiet(s,r) and ('Roll Forward' in rc('ui','find','role=button')),'rollback tree')
    print('rolled',snapshot(),flush=True)
finally:
    stop.set();t.join()
    rc('quit')
