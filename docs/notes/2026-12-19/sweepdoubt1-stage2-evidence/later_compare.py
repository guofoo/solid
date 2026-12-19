from compare_class import *
from pathlib import Path
def rows(d):
 r=read(d+'/later.tsv');res={(a['case'],a['op']):a for a in r};assert len(res)==len(r);return res
a=rows('main2');b=rows('ii2')
print('read',len(a),len(b))
assert a.keys()==b.keys()
def compare(row,col):return row['main_'+col]!=row['ii_'+col]
table=[]
for (name,op),u in a.items():
 v=b[name,op]
 tracked='/' in name
 file=Path(name).name if tracked else name+'_'+op+'.json'
 saved=[Path(d,'saved',file).read_bytes() for d in ('main2','ii2')]
 row=dict(case=name,op=op,group='tracked' if tracked else 'line' if name.startswith('line_') else 'stock' if op=='stock' else 'later',truth=u['truth'],saved='saved/'+file,main_bytes=len(saved[0]),ii_bytes=len(saved[1]),bytes_equal=saved[0]==saved[1])
 assert u['truth']==v['truth']
 # Additional closed forms for the four-sided section and a box piercing the two parallel z faces.
 if not tracked:
  k,R,p=name.split('_');r=float(R[1:]);s=r/2
  stock=float(a[name,'stock']['truth'])
  rect=p in ('square','in')
  if op=='box_cut' and rect:row['truth']=stock-.22*.31*s**3
  if op in ('wall_fillet','wall_chamfer') and rect:
   d=0 if p=='square' else s/4
   f=s*.04;w=s/2 if p=='square' else .375*s
   A=f*f*(.5 if op=='wall_chamfer' else 1-pi/4)
   setback=f/3 if op=='wall_chamfer' else f*(1-1/(6*(1-pi/4)))
   l,t={'line':(2*r,0),'90':(r*pi/2,pi/2),'180':(r*pi,pi),'closed':(r*tau,tau),'LAL':(r*(2+pi/2),pi/2),'S':(r*pi,0)}[k]
   row['truth']=stock-A*(l+(w-d-setback)*t)
  if k in ('line','LAL') and op in ('end_fillet','end_chamfer'):
   f=s*.04
   A=f*f*(.5 if op=='end_chamfer' else 1-pi/4)
   setback=f/3 if op=='end_chamfer' else f*(1-1/(6*(1-pi/4)))
   row['truth']=stock-A*(s if rect else tau*(s/2-setback))
  if op=="shell" and k!="180":
   from shellhand import shellhand
   row['truth']=shellhand(stock,k,r,p,2048)
   assert abs(row['truth']-shellhand(stock,k,r,p,1024))<1e-8
 if tracked and op=='Extrude 1':
  import json
  d=json.loads(saved[0]);i=next(i for i in d['items'] if i['id']==8)
  if i['extrude'].get('draft')==5.0:
   h=i['extrude']['height'];r=next(i for i in d['items'] if i['id']==7)['sketch']['curves'][0]['radius'];t=r-h*tan(radians(5));row['truth']=pi*h*(r*r+r*t+t*t)/3
 for key,z in [('main_',u),('ii_',v)]:
  row.update({key+c:j for c,j in z.items() if c not in ['case','op','truth']})
  if row['truth']!='' and z['state']=='built':
   t=float(row['truth']);e=abs(float(z['numeral'])-t);h=float(z['step'])
   row.update({key+'in_est':abs(float(z['value'])-t)<=float(z['error']),key+'half':e<=h/2,key+'full':e<=h,key+'miss':float(z['numeral'])-t})
 for c in ['state','why','stored','described','resolved','stock_faces','stock_edges','faces','edges','text','exact']:
  row[c+'_changed']=compare(row,c)
 for c in ['in_est','half','full']:
  row[c+'_lost']=row.get('main_'+c)==True and row.get('ii_'+c)==False
 row['counts_changed']=any(row[c+'_changed'] for c in ('stock_faces','stock_edges','faces','edges'))
 table.append(row)
write('stage2_later.tsv',table)
for label in ['all','later','stock','tracked','line']:
 l=[v for v in table if label=='all' or label==v['group']]
 print(label,len(l),'files',len(set(a['saved'] for a in l)),'bytes changed',sum(not a['bytes_equal'] for a in l),'failed',*[sum(a[k+'_state']=='failed' for a in l) for k in ['main','ii']],'oracles',sum('main_half' in a for a in l))
 print({k:sum(v[k] for v in l) for k in table[0] if k.endswith(('_changed','_lost'))})
 for f in ['main_half','ii_half','main_full','ii_full','main_in_est','ii_in_est']:
  print(f,collections.Counter(v.get(f) for v in l))
for k in ['state_changed','why_changed','resolved_changed','counts_changed','half_lost','full_lost','in_est_lost']:
 print(k,collections.Counter(x['op'] for x in table if x[k]))
 for v in [v for v in table if v[k]][:4]:
  print(v['case'],v['op'],v['truth'],*[tuple(v[z+'_'+p] for p in ['state','why','faces','edges','text','step','value','error','resolved']) for z in ['main','ii']])
print('line differing',sum(a[k]!=b[k] for k in a if k[0].startswith('line_')))
