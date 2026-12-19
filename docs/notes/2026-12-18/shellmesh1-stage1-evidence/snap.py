from groups import *
from replay import *
import copy
f=open('contact.tsv','w')
tsv(f,'case','mode','count vertices changed','max move','support','V','V hand','A','A hand','doubled area','conflicts','refused')
for n,d in cases():
 if n not in bad or group(n) not in ['stockD','sheetD','flip']:continue
 h=hand(n);m=d['false'];tol=s[n]['c']['tol']
 for mode in ['original','rim','all']:
  mesh=copy.deepcopy(m['inner']);moves=[]
  if mode!='original':
   for p in mesh[0]:
    for j,b in enumerate(h['i']):
     if j not in ([2,3,1] if h['U'] else [2,3]) and mode=='rim':continue
     delta=abs(float(b)-p[j//2])
     if 0<delta<(1e-6 if group(n)=='flip' else tol):
      p[j//2]=float(b);moves.append(delta)
  save('contact.in',m['stock'],inner=mesh)
  res=next(graph('contact.in',['same']))[1]
  if res is None:print(n,'empty');continue
  r=measure(tri(res),h,'r')
  rep=subprocess.check_output(['./reasons'],stdin=open('contact.in'),text=True)
  Path(n+'.'+mode+'.txt').write_text(rep)
  tsv(f,n,mode,len(moves),max(moves or [0]),r['why'],r['vol'],h['V'],r['area'],h['A'],r['rev'],rep.count('conflict operand'),rep.count('rejected'))
