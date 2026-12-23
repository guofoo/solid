from analyze import *
names=['base','E','T','D','wide']
summary=[]; moves=[]; refusal=[];selected=[]; links=[]
for name in names:
 data=list(csv.DictReader(open(p/(name+'.tsv')),delimiter='\t'))
 if name=='base':base={r['id']:r for r in data}
 for op in ['C','F','all','natural']:
  a=[r for r in data if (r['mode']!='mesh' if op=='natural' else op=='all' or op==r['op'])]
  for q in ['V','A']:
   row=dict(trial=name,op=op,figure=q,N=len(a))
   for route in ['exact','L2','L3','L4','filletMesh','forced','refused']:row[route]=sum(r['route']==route for r in a)
   for k in ['exactRight','exactInside','exactOutside','triRight','triInside','triOutside']:row[k]=sum(r['class'+q]==k for r in a)
   for k in ['inside','half','full']:row[k+'Miss']=sum(r[k+q]=='False' for r in a)
   row['hidden']=sum(r['route']!='refused' and r['written'+q]=='-' for r in a)
   for k in ['coarser','finer','becameRight','lostRight','insideOut','outsideIn','moved','worse','better']:
    row[k]=0
   for r in a:
    b=base[r['id']]
    row['becameRight']+=r['class'+q].endswith('Right') and not b['class'+q].endswith('Right')
    row['lostRight']+=b['class'+q].endswith('Right') and not r['class'+q].endswith('Right')
    if 'refused' in (r['route'],b['route']):continue
    row['coarser']+=float(r['step'+q])>float(b['step'+q]);row['finer']+=float(r['step'+q])<float(b['step'+q])
    row['insideOut']+=r['inside'+q]=='False' and b['inside'+q]=='True'
    row['outsideIn']+=r['inside'+q]=='True' and b['inside'+q]=='False'
    row['moved']+=abs(float(r[q.lower()])-float(b[q.lower()]))>1e-8
    diff=abs(float(r['offset'+q]))-abs(float(b['offset'+q]))
    row['worse']+=diff>1e-8;row['better']+=diff< -1e-8
   summary.append(row)
 for r in data:
  if r['route']=='refused':
   why='width true, bore intersects the strip' if r['pre'] in ('inside','cross') else 'algorithm failed, not physically impossible (width equality)'
   refusal.append(dict(trial=name,id=r['id'],sentence=r['sentence'],judgment=why))
  if r['length']=='2' and r['size']=='4' and r['height']=='12' and (r['alpha'],r['beta']) in [('45','45'),('0','45')]:
   selected.append(dict(trial=name,**r))
for name in ['base','E','T','D','linksbase','linksskip','linkslegacy']:
 for id,r in read(name).items():
  if id in ['named','C-mini-L0.5-a45-b45-h3-s2','C-mini-L0.5-a45-b45-h3-s1.1','C-mini-L0.5-a45-b45-h3-s2.5','C-plain-hole-2-4','C-miniHole-L0.5-a45-b45-h3-s1','F-mini-L0.5-a45-b45-h3-s2']:
   links.append(dict(trial=name,**r,V=base[id]['V'],A=base[id]['A']))
write('links',links);write('summary',summary);write('refusals',refusal);write('class',selected)
