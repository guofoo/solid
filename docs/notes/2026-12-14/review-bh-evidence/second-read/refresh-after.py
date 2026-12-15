from ui import *
rec=r/'windows'/sys.argv[1]
pid=re.search(r'\[makepad-remote\] pid=(\d+) ',(rec/'app.log').read_text())[1]
assert rec.name.startswith('main-stationary') and not gone(pid)
def send(*args):
    return subprocess.check_output([r/'baseline/target/release/solid-remote',pid,*args],text=True)
def read():
    return send('ui')
u=read()
assert 'Pick a support edge or face' in u and 'Length 2 = 45 mm' in u and '1 closed outline, area 1200 mm2' in u
(rec/'before-reselection.txt').write_text(u)
send('grab','out='+str(rec/'before-reselection.png'))
print(rec.name,pid,date(),flush=True)
print(send('ui','act','q=role=button name="Line"','press','wait=1'))
t=read()
(rec/'after-reselection.txt').write_text(t)
print([v for v in rows(t) if 'Length 2' in v],status(t))
