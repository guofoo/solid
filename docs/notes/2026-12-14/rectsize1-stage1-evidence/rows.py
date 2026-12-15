from audit import *
def rowtest(hold,second):
 key='SY' if second else 'SX'
 name=key+'-'+hold
 f=fixture('H' if second else 'W',hold)
 s=f.s
 f.doc['version']=31
 rel=[]
 copies=[]
 for x,y in [(65,0),(0,55),(65,55)]:
  ids=[]
  for p in [f.side,f.side+1]:
   a,b=f.xy[p-1]
   q=f.point(a+x,b+y)
   ids.append(q)
   for axis,shift in [('x',x),('y',y)]:
    f.relation('translation_'+axis,a=p,b=q,value=shift)
    rel.append(s['constraints'][-1]['id'])
    s['constraints'][-1].pop('number')
  copies.append([f.curve('line',a=ids[0],b=ids[1],drawing=True)])
 s['patterns']=[dict(kind='row',count=[2,2],spacing=[65,55],direction='x',seeds=[f.side],copies=copies,relations=rel,guides=[])]
 s['next_ids']=[1+len(s[k]) for k in ['points','curves','constraints']]
 u,v,w,h,z=f.bounds
 f.bounds=[u,v,max(w,f.x+105),max(h,f.y+55+second*f.h),z]
 with window(name,f.doc):
  ui=select(f)
  assert 'Edit Sketch Row' in ui,fields(ui)
  index=4 if second else 1
  target='75' if second else '85'
  readings=[]
  base=save('base')
  for i in range(4):
   if i:
    ui=remote('ui')
    node,old=fields(ui)[index]
    assert old in [str([65,55][second]),target],fields(ui)
    assert remote('ui','type','node='+node,'t='+target,'from=0','to='+str(len(old))).startswith('handled:')
    press('Apply Row')
    ui=snapshot('after'+str(i))
   bar=status()
   panelvalue=fields(ui)[index][1]
   pose=save('after'+str(i)) if i else base
   pattern=pose['patterns'][0]
   filevalue=number(pattern['spacing'][second])
   assert filevalue==panelvalue,(filevalue,panelvalue)
   original={**base,'constraints':[c for c in base['constraints'] if c['id'] not in rel]}
   error,changes=check(pose,original)
   for n,(col,row) in enumerate([(1,0),(0,1),(1,1)]):
    cp=next(c for c in pose['curves'] if c['id']==pattern['copies'][n][0])
    for p,pt in [(f.side,cp['a']),(f.side+1,cp['b'])]:
     assert math.dist(coords(base)[p],coords(pose)[p])<1e-6
     for j,k in enumerate((col,row)):
      assert abs(coords(pose)[pt][j]-coords(pose)[p][j]-k*pattern['spacing'][j])<1e-6
   readings.append(dict(cell=name,attempt=i,wanted=target,file=filevalue,properties=panelvalue,bar=bar,error=error,sort='base' if not i else 'reached' if filevalue==target else 'miss'))
  print(name,readings[1],flush=True)
  (parts/name/'rows.json').write_text(json.dumps(readings,indent=2))
if __name__=='__main__':
 for a in (sys.argv[1:] or holds):
  for b in [0,1]:
   try:
    if not (parts/(('SY-' if b else 'SX-')+a)/'rows.json').exists():rowtest(a,b)
   except Exception:print('FAIL',a,b,traceback.format_exc(),flush=True)
