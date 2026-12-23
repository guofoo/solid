from analyze import write
from pathlib import Path
from collections import Counter
import re
p=Path(__file__).parent
def load(name):
 data={}
 for l in (p/(name+'.out')).read_text().splitlines():
  if l.startswith(('ROW ','LINK ','ROUTE ')) and ' | ' in l:
   a,b=l.split(' | ',1)
   typ,k=a.split(' ',1)
   if typ=='LINK':k='LINK '+k
   key='route' if typ=='ROUTE' else 'measure'
   data.setdefault(k,{})[key]=b
 return data
old,new=load('origloft'),load('loftfinal')
print('runs',len(old),len(new),'unmatched',len(set(old)^set(new)))
rows=[]
for k in sorted(set(old)|set(new)):
 a,b=old.get(k,{}),new.get(k,{})
 if a==b:continue
 why='extended Fillet joins the three pieces. Plain Chamfer now cuts the run' if b.get('route')=='Some(Plain)' or k.startswith('LINK ') else 'Fillet now reaches arc pick. Later Chamfer still fails with existing varying angle sentence.'
 rows.append(dict(id=k,oldroute=a.get('route',''),newroute=b.get('route',''),before=a.get('measure',''),after=b.get('measure',''),why=why))
print(len(rows),Counter((r['oldroute'][:14],r['newroute'][:14],r['why'][:8]) for r in rows))
write('lofts',rows)
walls=[]
for a,b in zip((p/'wallmain.txt').read_text().splitlines(),(p/'wallhead.txt').read_text().splitlines()):
 if a==b:continue
 x=a.split(' | ');y=b.split(' | ')
 assert x[:2]==y[:2] and x[3]==y[3] and x[5:]==y[5:]
 walls.append(dict(wall=x[0],finish=x[1],hand=x[3],before=x[2],after=y[2],beforeError=x[4],afterError=y[4],result=x[5],sentence=x[6]))
print('walls',len(walls),'closer',sum(abs(float(r['beforeError']))>abs(float(r['afterError'])) for r in walls))
write('walls',walls)
