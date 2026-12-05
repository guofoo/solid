from parts import *
T=json.loads((out/'truth.json').read_text())
a=5;b=a+.00001;vol=180000
# In an intersection of two concentric drilled bars the larger bore survives. In a union the smaller survives.
for mode in ['intersection','union']:
 for swap in [False,True]:
  r1,r2=(b,a) if swap else (a,b)
  items=[box(1,30,200,30),hole(2,1,2*r1,(0,100,0),(0,1,0)),box(3,30,200,30),hole(4,3,2*r2,(0,100,0),(0,1,0)),comb(5,2,4,mode="intersect" if mode=="intersection" else mode)]
  R=max(a,b) if mode=='intersection' else min(a,b)
  save('coax-'+mode+str(int(swap)),items,vol-200*pi*R*R,'two standalone drilled rectangular bars sharing one axis, '+mode+' retains radius '+str(R),25800-2*pi*R**2+2*pi*R*200)
# A concentric through cutter starting at the opposite uncut face of a blind bore.
# Same stock as the previous probes. The larger second through bore genuinely covers the blind bore everywhere.
for depth in [1,50,100,199]:
 items=[box(1,30,200,30),hole(2,1,10,(0,100,0),(0,1,0),depth),hole(3,2,2*b,(0,-100,0),(0,-1,0))]
 save('coax-opposed-through-'+str(depth),items,vol-pi*b*b*200,'small blind hole first, then larger through hole from opposite intact end',25800-2*pi*b*b+2*pi*b*200)
T.update(rows);(out/'truth.json').write_text(json.dumps(T,indent=2))
