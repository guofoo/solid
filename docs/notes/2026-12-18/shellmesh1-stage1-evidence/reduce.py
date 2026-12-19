from groups import *
from replay import *
from stage import gap,vstats
def handcut(h,tools):
 b=h['b'];t=h['t']
 coords=[set(b[2*j:2*j+2]) for j in range(3)]
 boxes=[]
 for u,v in zip(tools[::2],tools[1::2]):
  ext=bounds([u[1]+v[1]])
  bb=[max(l,D(str(x)).quantize(t)) if j%2==0 else min(l,D(str(x)).quantize(t)) for j,(l,x) in enumerate(zip(b,ext))]
  boxes.append(bb)
  for j,x in enumerate(bb):coords[j//2].add(x)
 axes=[sorted(x) for x in coords]
 cells=set();V=D(0);A=D(0)
 for c in itertools.product(*(range(len(ax)-1) for ax in axes)):
  if any(all(box[2*j]<=axes[j][l] and axes[j][l+1]<=box[2*j+1] for j,l in enumerate(c)) for box in boxes):continue
  cells.add(c)
 for c in cells:
  ds=[ax[j+1]-ax[j] for ax,j in zip(axes,c)]
  V+=math.prod(ds)
  for j in range(3):
   for direction in [-1,1]:
    nb=list(c);nb[j]+=direction
    if tuple(nb) not in cells:A+=ds[j-1]*ds[j-2]
 return V,A
reps=['box_3K4000T0.11','flat_3K35T0.49','flat_2K47T0.05','box_3K300000T0.05','box_3K300000T0.0501','box_3K300000T0.055','box_3K416667T0.052']
def reproduce(j,m,h,tools):
 save('try.in',m['stock'],tools)
 x=next(graph('try.in',['base']))[1]
 if not x:return False
 V,A=handcut(h,tools);v,a=vstats(x);dv=v-float(V)
 if j==1:return gap(x)>=5
 if j==2:return .005<abs(dv)<.1 and any(l.startswith('flip') and abs(float(l.split()[1]))>.005 for l in subprocess.check_output(['./motions'],stdin=open('try.in'),text=True).splitlines())
 if j==3:return abs(dv)>.05 and abs(dv)<1 and any(l.startswith('shift') and float(l.split()[1])>1e-7 for l in subprocess.check_output(['./motions'],stdin=open('try.in'),text=True).splitlines())
 if j==4:return abs(dv)>1e11 and not gap(x) and any(l.startswith('shift') and float(l.split()[1])>.04 for l in subprocess.check_output(['./motions'],stdin=open('try.in'),text=True).splitlines())
 if j==5:return dv>5e11 and not gap(x) and 'label_conflicts: 1' in subprocess.check_output(['./motions'],stdin=open('try.in'),text=True)
if __name__=='__main__':
 f=open('reduced.tsv','w')
 tsv(f,'id','source','operand','triangles_swept','mode','hand_V','V','hand_A','A','open_edges','dV','dA')
 for n,d in cases():
  if n not in reps:continue
  j=reps.index(n)+1;m=d['false'];h=hand(n);tools=m['tool'];last=j>=6
  if not last:
   pairs=list(zip(tools[::2],tools[1::2]))
   found=False
   for size in range(1,len(pairs)+1):
    for choice in itertools.combinations(pairs,size):
     small=list(itertools.chain(*choice))
     if reproduce(j,m,h,small):tools=small;found=True;break
    if found:break
   V,A=handcut(h,tools)
  else:V,A=h['V'],h['A'];tools=[]
  path='case%d.in'%j;save(path,m['stock'],tools,m['inner'] if last else None)
  print(j,n,len(tools),V,A)
  for mode,x in graph(path,['original','reverse','center','weld']):
   if not x:print('empty',n,mode);continue
   v,a=vstats(x)
   tsv(f,j,n,'mesh' if last else 'hulls',fmt(k for k,v in tools),mode,V,v,A,a,gap(x),v-float(V),a-float(A))
