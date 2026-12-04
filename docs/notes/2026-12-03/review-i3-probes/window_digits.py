from window_common import *
from decimal import Decimal
from math import pi
for log in ['digits','digits-extra']:
 text=(o.parent/'i3logs'/log).read_text()
 for name,row,t,raw,b in re.findall(r'DIGIT (\S+) id=\d+ row="([^"]*)" truth=([\d.]+) built=([\d.]+) exact=true error=[\d.]+ bound=Some\(([^)]+)\)',text):
  path=o/('digit-'+name+'.solid')
  with opened(path,'digits-'+name) as w:
   w.press(row)
   def actual():
    ui=w.rc('ui');m=re.search(r'mm, volume ([\d.]+) mm3',ui)
    if '(checking exact geometry)' in ui or '(checking)' in ui or not m:return False
    return m[1]
   shown=w.until('settled exact volume for '+name,actual);v=Decimal(shown);truth=Decimal(t);step=Decimal('1').scaleb(min(-3,v.as_tuple().exponent)) if '.' not in shown or len(shown.split('.')[1])<3 else Decimal('1').scaleb(v.as_tuple().exponent)
   print('WINDOW',name,'shown',shown,'truth',truth,'difference',v-truth,'model error',Decimal(raw)-truth,'bound',b,flush=True)
