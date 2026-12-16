import json,os,pathlib
p=pathlib.Path(__file__).parent
def doc(n):return json.load(open(p/'parts'/(n+'.solid')))
def write(n,d):
 f=p/'parts'/(n+'.solid');f.write_text(json.dumps(d));print(f)
for n in ['Bchamfer-large','F1achamfer','F1abottom','F1aside','F1achamfer','F1apair']:
 d=doc(n);i=d['items'][-1];i['chamfer']['size']={'Bchamfer-large':1.0913208256456928,'F1achamfer':1.0913208256456928,'F1aside':0.9850853431309601,'F1abottom':0.9163208256456928,'F1apair':0.9850853431309601}[n]
 write('set'+n,d)
for n in ['Bchamfer-large','F1achamfer']:
 for k in [1,2]:
  d=doc(n);i=d['items'][-1];i['chamfer']['size']=k
  j=doc('Bfillet-small')['items'][-1];j['id']=8;j['fillet']=dict(source=i['id'],radius=.2,edges=[[0.,40.,7.5-k]])
  d['items'].append(j);d['next_id']=12
  write('dep'+str(k)+n,d)
for m in [4,8,10,12,16,18,22,24,28,30,32,36]:
 d=doc('F1ashell')
 for i in d['items']:
  if i['id']==9:i['plane']['offset']=m
  if i['id']==10:
   s=i['sketch'];fac=(8+m*7/40)/11.5
   for pt in s['points']:pt['at']=[x*fac for x in pt['at']]
   for c in s['constraints']:
    if 'value'in c:c['value']*=fac
 write('wall'+str(m),d)
