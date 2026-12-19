from data import *
where=open('where.tsv','w');probe=open('probe.tsv','w');walls=open('walls.tsv','w');allm={}
tsv(where,'case','boundary','support','triangles','edge_balance','unpaired','multiple','zero_area','bounds','hand_bounds','V_signed','V_hand','A','A_hand','planes_-X+X-Y+Y-Z+Z_outer_then_inner','hand_planes','unplaced_area','reversed_area','opening_overlap','outside_inner_trim','max_plane_error_mm','triangles_by_plane','notes')
tsv(walls,'case','phase','t','-X min:max','+X min:max','-Z min:max','+Z min:max','worst triangle (index,plane,vertices)')
tsv(probe,'case','scan','first','inner','raw','display','step_misses','shown_V','Vhand','shown_A','Ahand','Vactual','Aactual','Vstep','Astep','off_inner','off_raw','overlap','reverse','gaps','multiple','check')
def mat(q):
 return {k:v for k,v in q.items() if k!='worst'}
for n,d in itertools.chain(cases(),cases('extra.out'),cases('small.out')):
 h=hand(n);m=d['false']
 if 'raw' not in m:print(n,list(m),m.get('error'));continue
 a=measure(tri(m['stock']),h,'a')
 c=measure(tri(m['inner']),h,'c')
 r=measure(tri(m['raw']),h,'r')
 e=measure(m['display'],h,'r') if 'display'in m else None
 assert a['why']=='OK' and not a['gap'] and not a['multi'] and a['vol']==float(h['stock']),(n,a)
 assert all(x==y for j,u,x,y in m['open']) and m['split']==['false']
 first='c' if c['why']!='OK' else 'd' if r['why']!='OK' else 'e' if e and e['why']!='OK' else '-'
 read=m.get('read',['-']*13)
 steps=[]
 if e:
  for letter,value,truth,step in zip('VAxyz',read[3:5]+[f'{x:.3f}' for x in json.loads(read[5])],[h['V'],h['A'],h['X'],h['Y'],0],read[6:8]+[read[8]]*3):
   if abs(D(value)-truth)>D(step):steps.append(letter)
  if steps and first=='-':first='e'
 allm[n]=dict(a=mat(a),c=mat(c),r=mat(r),e=e and mat(e),first=first,read=read,steps=steps,ordinary=d.get('true',{}).get('read'),check=m['check'])
 tsv(probe,n,fmt(bad.get(n,[])),first,c['why'],r['why'],e and e['why'],fmt(steps),read[3],h['V'],read[4],h['A'],read[1],read[2],*read[6:8],c['maxerr'],r['maxerr'],r['overlap'],r['rev'],r['gap'],r['multi'],fmt(m['check']))
 for phase,q,key,v,bnd in [('a',a,'a','stock','b'),('b',None,None,None,None),('c',c,'c','inner','i'),('d',r,'r','V','b'),('e',e,'r','V','b')]:
  if phase in 'cd':
   def wall(j):
    return ':'.join('%.9f'%x for x in q['ds'][j]) if j in q['ds'] else '-'
   tsv(walls,n,phase,h['t'],*[wall(j) for j in [0,1,4,5]],q['worst'])
  if n not in selected:continue
  if phase=='b':
   tsv(where,n,phase,'OK',*['-']*19,'normal,seed,coplanar,reached '+str([(u,j,x,y) for j,u,x,y in m['open']])+' split_cap='+m['split'][0]);continue
  if q is None:tsv(where,n,phase,'refused',*['-']*19,m.get('error'));continue
  text='-'
  if phase=='a':
   text='whole edges; +X additionally split at Z=0 on Lofts; bands '+('2,2,1,1,2,2' if n.startswith('flat') else '1,1,1,1,1,1')
  if phase=='c':text='wall_layers; offsets %d hulls %d'%(len(m['offsets']),len(m['tool']))
  if phase=='d':text='check_volume stock,result '+fmt(m['check'])
  if phase=='e':text='mesh V,A '+fmt(read[1:3])+' shown V,A,local xyz '+fmt(read[3:5]+[str([round(x,3) for x in json.loads(read[5])])])+' steps '+fmt(read[6:9])+' misses '+fmt(steps)+' ordinary '+str((allm[n]['ordinary'] or [])[:6] or 'Loft fallback expected')
  tsv(where,n,phase,q['why'],q['n'],('closed' if not q['multi'] else 'balanced with contacts') if not q['gap'] else 'open',q['gap'],q['multi'],q['flat'],fmt(q['bounds']),fmt(h[bnd]),q['vol'],h[v],q['area'],sum(h[key]),fmt(q['ar']),fmt(h[key]),q['other'],q['rev'],q['overlap'],q['outside'],q['maxerr'],fmt(q['counts']),text)
json.dump(allm,open('stats.json','w'))
print(len(allm))
