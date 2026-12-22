from analyze import *
def write(file,cols,rows):
 with open(S/(file+'.tsv'),'w') as f:
  w=csv.writer(f,delimiter='\t',lineterminator='\n')
  w.writerow(cols.split());w.writerows(rows)
def figure(read,r):
 if not read.startswith('Some'):return '-'
 return ('about ' if r!='exact' else '')+('{:.3f}'.format(float(read[5:-1])).rstrip('0').rstrip('.'))
def rows(tree,group):
 names=[tree+'-'+group]
 if tree=='base' and group=='band':
  names=['base-grid']+['base-bis'+str(j) for j in range(14) if (S/f'base-bis{j}.out').exists()]
 for name in names:
  for key,w,r,t,v,e,raw,read,u,msg,f,ne,nv,um,tol in parse(name):
   case='part';size='-'
   if group!='parts':
    if key.startswith('stock'):case='stock'
    else:
     size=key.split()[-1]
     case='fit' if (float(size)<=float(w) if group=='band' else float(t)>0) else 'over'
   if float(t)<0: t='-'
   delta=float(v)-float(t) if v!='-' and t!='-' else '-'
   held='-' if delta=='-' else ('yes' if abs(delta)<=float(e) else 'no')
   if group=='parts':f=ne=nv=um=tol='-'
   yield [tree,key,case,w,size,r,t,v,e,delta,held,figure(read,r),raw,f,ne,nv,um,tol,u,msg]
cols='tree case kind width size route hand_or_limit value doubt delta covered written raw faces edges vertices unmeasured body_tol mesh_unmeasured sentence'
summary=[]; changes=[];pc=[]
for group in ['band','width','parts']:
 data=[]
 for tree in sys.argv[1:]:
  a=list(rows(tree,group))
  data+=a
  if tree=='base':base={r[1]:r for r in a}
  assert set(base)=={r[1] for r in a} and len(a)==len(base)
  for kind in sorted({r[2] for r in a}):
   b=[r for r in a if r[2]==kind]
   summary.append([group,tree,kind,len(b),*[sum(r[5]==rt for r in b) for rt in ['exact','L2','L3','L4','failed']],*[sum(r[10]==c for r in b) for c in ['yes','no']],sum(r[5]!=base[r[1]][5] for r in b),sum(r[11]!=base[r[1]][11] for r in b),sum(r[8]!=base[r[1]][8] for r in b)])
  for r in a:
   z=base[r[1]]
   if r[5]!=z[5]:changes.append([group,z[5],z[11]]+r)
   if group=='parts' and (r[5:9]!=z[5:9] or z[11]!=r[11] or z[-1]!=r[-1]):pc.append([z[5],z[11],z[7],z[8],z[-1]]+r)
 if group=='band':data.sort(key=lambda r:tuple(map(float,r[1].split())))
 write(group,cols,data)
write('summary','group tree kind n exact L2 L3 L4 failed held missed route_changes figure_changes doubt_changes',summary)
write('routes','group base_route base_figure '+cols,changes)
write('parts-changed','base_route base_figure base_value base_doubt base_sentence '+cols,pc)
print((S/'summary.tsv').read_text())
