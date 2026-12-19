from pathlib import Path
import json,re,math,sys,collections
p=Path(__file__).parent
def tsv(f):
 for l in open(p/f):
  x=l.rstrip().split('\t')
  if len(x)>4:yield Path(x[0]).stem,x
def results():
 return {k:v for f in ('table.tsv','cuts.tsv') for k,v in tsv(f)}|{'mesh-'+k:v for k,v in tsv('mesh.tsv')}
E=results()
W={l.split(' ',1)[0]:json.loads(l.split(' ',1)[1]) for f in ('windows.txt','cutui.txt') for l in open(p/f)}
def step(e):return 10**max(-3,math.ceil(math.log10(2*e))) if e>0 else .001
def digits(v,st):
 return str(round(v/st)) if v else ''
def check(v,exact,st):
 a=digits(v,st);b=digits(exact,st)
 return str(next((j for j,(c,d) in enumerate(zip(a,b)) if c!=d),len(a)))+'/'+str(len(a))+('!' if abs(v-exact)>st+1e-8 else '*' if a!=b else '')
def row(n):
 k=n.replace('mesh-','') if n.startswith('mesh') else n[:2]+'e'+n[3:]
 x,y=E[n],E[k];u=W[n];w=W[k]
 true=float(y[4]);v=float(x[5]);st=float(x[7])
 if n.startswith('F') and 'shell' in n:true=5012.0946917035*int(n[1])**3
 measure=u['measure'].replace('about ','').replace(' mm, ', '/').replace(' x ','×').replace(' mm3','').replace('volume unavailable','—')
 size,num=measure.split('/')
 mass=u.get('body_mass','').replace('Mass about ','').replace(' g','') or '—'
 ac=u.get('mass_note','').replace('about ','').replace(' mm2, centre ','/').replace(' (approximate)','').replace(', ',',') or '—'
 flags=''
 if num!='—':
  assert abs(float(num)-round(v/st)*st)<1e-5,(n,v,st,num)
  if abs(float(mass)-true/1000)>step(float(x[6])/1000)+1e-8:flags+='M'
  if abs(float(ac.split('/')[0])-float(y[9]))>step(float(x[10]))+1e-8:flags+='A'
  center=lambda z:[float(q) for q in re.search(r'centre \((.*?)\)',z['mass_note'])[1].split(',')]
  if any(abs(q-r)>step(float(x[13].split('], ')[1][:-1]))+.000501 for q,r in zip(center(w),center(u))):flags+='C'
 if any(abs(float(q)-float(r))>.001001 for q,r in zip(size.split('×'),w['measure'].split(' mm,')[0].split(' x '))):flags+='S'
 key=n.replace('mesh-B','B-').replace('chamfer-large','top').replace('chamfer-side','side').replace('fillet-small','fillet')
 key=key.replace('1a','1 ').replace('2a','2 ')
 if num!='—':st=max(st,10**(-len(num.partition('.')[2])))
 print('|'+key+'|'+measure+'|'+mass+'/'+ac+'|'+x[4]+('→'+x[5] if x[4]!=x[5] else '')+'|'+y[4]+'|'+(format(abs(true-v),'.6g') if abs(true-v)>=1e-8 else '<10⁻⁸')+'|'+(check(float(num),true,st) if num!='—' else '—')+(' '+flags if flags else '')+'|')
 print(n,'step',x[7],'error',x[6],'area error',x[10],'area step',step(float(x[10])),'deltaA',float(x[9])-float(y[9]),'T',x[14],'UI',w['measure'],file=sys.stderr)
if __name__=='__main__':
 for g in ['F1','F2','R1','R2']:
  for c in ['fillet','chamfer','shell','hole','cut','pattern','mirror','pair','trio']+(['bottom','side','square'] if g=='F1' else []):row(g+'a'+c)
 for k in sorted(E):
  if k.startswith('mesh-'):row(k)
