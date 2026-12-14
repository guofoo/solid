from pathlib import Path
import os,json
v=Path(os.environ['V']);w=Path(os.environ['P']); q=w/'crates/model/tests'
def diff(a,b,p=''):
 if a==b:return
 if type(a)==type(b)==dict:
  for k in set(a)|set(b):diff(a.get(k),b.get(k),p+'.'+str(k))
 elif type(a)==type(b)==list and len(a)==len(b):
  for i,(x,y) in enumerate(zip(a,b)):diff(x,y,p+str(i))
 else:print('DIFF',p,a,b)
def pair(k):
 def inp(p):return (v/'windows'/(p+'-'+k)/(k+'.solid')).read_bytes()
 a,b=inp('old'),inp('new')
 print('PAIR',k,len(a),a==b)
 if a!=b:diff(json.loads(a),json.loads(b))
 return a
if __name__=='__main__':
 for k in ['ref','ref2','tied','dist','narrow']:
  a=pair('replay-'+k)
  if k!='narrow':
   tag=(q/'shown-as-tag/rel-edge.solid' if k=='ref' else next((q/'follows-as-tag').glob(('distance' if k=='dist' else k)+'*released.solid')))
   print('v recorded',a==tag.read_bytes())
  else:print(json.loads(a)['items'][1]['sketch']['points'][:4])
