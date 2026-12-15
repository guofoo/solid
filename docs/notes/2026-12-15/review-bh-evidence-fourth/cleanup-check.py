from pathlib import Path
from collections import Counter
import subprocess,os,re
s=Path(os.environ['S'])
def date():return subprocess.check_output(['date'],text=True).strip()
print(date())
ids=[]
for p in (s/'windows').glob('*/app.log'):
    result=re.findall(r'\[makepad-remote\] pid=(\d+)',p.read_text(errors='ignore'))
    if len(result)!=1:print('unexpected',p,result)
    ids+=result
allquit=[]
for p in s.glob('*.out'):
    t=p.read_text(errors='ignore')
    allquit+=re.findall('^quit (\\d+) exit 0 pgrep gone True$',t,re.M)
    if 'Traceback' in t: print(p.name,'script exceptions',t.count('Traceback'))
print('UI windows',len(ids),'successful quit checks',len(allquit),'missing',Counter(ids)-Counter(allquit),'extra',Counter(allquit)-Counter(ids))
check=subprocess.run(['pgrep','-fl',r'(^|/)solid( |$)'],text=True,capture_output=True)
assert check.returncode in (0,1)
mine=[x for x in check.stdout.splitlines() if str(s)+'/' in x or os.environ['W']+'/target/release/solid ' in x]
print('pgrep -fl review and trial commands still running',mine)
print('remote quit and pgrep immediate checks cover all our windows',Counter(ids)==Counter(allquit))
assert Counter(ids)==Counter(allquit) and not mine
