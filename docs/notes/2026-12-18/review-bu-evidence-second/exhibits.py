from window import *
from table import read
import math
def saved(d):
 d['click'](d['button']('Save'))
 d['wait'](lambda:'Saved' in str(d['reading']()),'save')
 shutil.copyfile(d['part'],p/'parts/AgainShell.solid')
 d['rc']('grab','out='+str(d['folder']/'actual.png'))
go('h:a:W-1-3-6',saved)
go('h:a:AgainShell')
new=read(p/'new-thin.out')
for (key,i,m),v in new.items():
 if m!='true' or v[0]=='ERR':continue
 _,k,n,j=key.split('-');k=float(k);n=int(n);t=float(j)*1e-8
 V=(64*t-4*t**2 if n==2 else 52*t-2*t**2)*24*k**3
 A=(3072-64*t-8*t*t if n==2 else 2496+56*t-4*t*t)*k**2
 if abs(float(v[4])-A)>.5*k*k or abs(float(v[1])-V)>.001*V:
  for mode in ['a','m']:
   for side in ['h','b']:
    if not (p/'ui'/(side+'_'+mode+'_'+key)).exists():go(side+':'+mode+':'+key)
for mode in ['m','a']:
 for side in ['h','b']:
  go(side+':'+mode+':LocalNarrowWall-1-3')
