from window_common import *
import shutil
o2=Path(os.environ['W'])
src=o2/'sheave-pattern.solid';path=o2/'sheave-pattern-w.solid';shutil.copy2(src,path);orig=path.read_bytes()
def lines(u,keys):return [l.strip()[:300] for l in u.splitlines() if any(k in l for k in keys)]
for visit in ['first','reopened']:
    with opened(path,'sheave-'+visit) as w:
        u=w.until('pattern row settled',lambda:(lambda u:u if re.search(r'button "Circular Pattern 1[^"]*cut\)"|button "Circular Pattern 1 \(failed\)"',u) and 'checking exact geometry' not in u else None)(w.rc('ui')))
        row=re.search(r'button "(Circular Pattern 1[^"]*)"',u)[1];print(visit,'ROW',row,flush=True)
        w.press(row)
        u=w.until('volume shown',lambda:(lambda u:u if re.search(r'volume \d',u) else None)(w.rc('ui')))
        print(visit,'STATUS',lines(u,['11,969']),flush=True)
        print(visit,'PANEL',lines(u,['olume','copy','Copy','cut','left out'])[:8],flush=True)
        b=w.save();print(visit,'save same bytes as the file opened',b==orig,flush=True)
