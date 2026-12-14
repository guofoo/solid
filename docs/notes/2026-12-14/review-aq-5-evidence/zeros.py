exec((__import__('pathlib').Path(__file__).parent/'custom.py').read_text().rsplit("if __name__",1)[0])
def pathpart(k,groups):
 d=json.loads(parts['thin'].read_text());s=d['items'][0]['sketch'];s.pop('datums',None)
 points=[];curves=[];outlines=[]
 for i,group in enumerate(groups):
  base=len(points)+1;n=len(group)
  for j,point in enumerate(group):
   points.append(dict(id=base+j,at=point))
   curves.append(dict(id=base+j,number=base+j,type='line',a=base+j,b=base+(j+1)%n))
  outlines.append(dict(id=i+1,curves=list(range(base,base+n))))
 s.update(points=points,curves=curves,outlines=outlines,constraints=[],next_ids=[len(points)+1,len(curves)+1,1])
 return put(k,d)
if __name__=='__main__':
 thin=[[0.,0.],[100.,0.],[100.,4e-9],[0.,4e-9]]
 exact=[[0.,30.],[30.,30.],[20.,30.],[20.,40.],[0.,40.]]
 for k,g in [('retrace',[thin[:2]+[[100.-1e-9,0.]]+thin[2:]]),('both',[thin,exact]),('tiny',[[[0.,0.],[1.,0.],[1.,2.e-12],[0.,2.e-12]]]),('shard',[[[0.,0.],[2500.,0.],[2500.,1e-13],[0.,1e-13]]]),('tiny2',[[[0.,0.],[.01,0.],[.01,1e-10],[0.,1e-10]]])]:
  f=pathpart(k,g)
  for p in ['old','new']:
   with ArcWindow(p,'zero-'+k,f) as v:
    t=ready(v);print('OPEN',p,k,bar(t))
    if 'Sketch 1' not in treerows(t):continue
    t=step(v,'Sketch 1')
    print('READ',p,k,[l.split('"')[1] for l in t.splitlines() if 'static_text "' in l and '1263,' in l][:6])
    steps(v,['Edit Sketch',fin],'edit');save(v)
