from pathlib import Path
import os,collections,math,sys
p=Path(os.environ['SECOND'])
def read(f):
 a={}
 for line in open(f):
  v=line.rstrip().split('\t');a[(Path(v[0]).stem,v[1],v[2])]=v[3:]
 return a
def analyze(group):
 files=[p/(n+'-'+group+'.out') for n in ['new','prior','main']] if group!='corpus' else [p/'corpus.out',p.parent/'newresults.out',p.parent/'oldresults.out']
 new,prior,main=map(read,files)
 def match(rec):return rec[0] if rec[0] in ['A','E','ERR'] else 'NO'
 count=collections.Counter()
 for id,v in new.items():
  if id not in prior or id not in main:continue
  key,i,m=id;stat=tuple(map(match,[main[id],prior[id],v]))
  kind='all'
  if group=='corpus':kind='gen' if '-shell-' in key else 'tracked'
  if group=='local':kind=key.split('-')[0]
  count[kind,m,stat]+=1
  if group=='thin':
   _,k,n,j=key.split('-');k=float(k);n=int(n);t=float(j)*1e-8
   V=(64*t-4*t**2 if n==2 else 52*t-2*t**2)*24*k**3
   A=(3072-64*t-8*t*t if n==2 else 2496+56*t-4*t*t)*k**2
   def err(r):
    if r[0]=='ERR':return 'ref'
    return '%.6g,%.6g'%(float(r[1])-V,float(r[4])-A)
   if m=='true' and (len(set(stat))>1 or v[0]!='ERR' and abs(float(v[4])-A)>.01):print(key,*stat,err(main[id]),err(v))
  elif len(set(stat))>1:print(key,i,m,*stat)
 for a,n in sorted(count.items()):print(a,n)
if __name__=='__main__':analyze(sys.argv[1])
