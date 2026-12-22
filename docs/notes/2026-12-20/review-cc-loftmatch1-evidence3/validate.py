import csv,math,collections
from tables import *
from walls import raw
def tabin(p):return list(csv.DictReader(open(p+'.tsv'),delimiter='\t'))
def by(o,b):return {r['file']:r for r in o if r['build']==b}
w=tabin('walls')
ref={(r['name'],r['wall']):r for r in w if r['build']=='main'}
o=tab('changes','name wall main_low main_high main_written main_step trial_hand trial_written trial_step trial_wrong main_interval_within_step')
for r in w:
 if r['build']!='head' or not r['rectHand']:continue
 m=ref[r['name'],r['wall']]
 assert m['wallVolume']
 ok=max(abs(float(m['written'])-float(m[k])) for k in ['lower','upper'])<=float(m['step'])
 o.writerow([r['name'],r['wall'],m['lower'],m['upper'],m['written'],m['step'],r['rectHand'],r['written'],r['step'],r['wrong_step'],ok])
o=tab('cut_counts','width height plusX minusX plusY minusY')
for w in (1700,1800,3000,30000,1300,1200):
 print('BEGIN',w,flush=True)
 v,f=raw('head-large-%d.raw'%w)
 h=w/10 if w in [1300,1200] else w
 a=[(x,y) for x,y,z in v if z==0]
 o.writerow([w,h,*[len(set(round(p[1-i],6) for p in a if abs(p[i]-s*t*.5)<1e-7))-1 for i,t in enumerate([w,h]) for s in [1,-1]]])
for b in labels:
 print('B',b,collections.Counter((r['repeat'],r['holds'],abs(float(r['finalWritten'])-float(r['hand']))<=float(r['finalStep'])) for r in tabin('limits') if r['build']==b))
 print('D',b,collections.Counter((r[1],r[3],r[10]=='[]') for r in logs(b,'D') if r[0]=='STATUS'))
 print('finish stock',b,collections.Counter((r['within_step'],r['written']) for r in tabin('chamfer_class') if r['build']==b))
 print('wall trial vs worker',b,collections.Counter((r['exact'],r['holds']) for r in tabin('worker_shells') if r['build']==b and r['family']!='proof'))
 print('record bytes',b,collections.Counter(r[b+'_canonical'] for r in tabin('all_parts') if r['lofts']!='0'))
print('limit changes')
d={b:{(r['case'],r['wall']):r for r in tabin('limit_walls') if r['build']==b} for b in labels}
print(collections.Counter((bool(r['refusal']),bool(d['head'][k]['refusal'])) for k,r in d['main'].items()))
print('differences',[(k,b['refusal']) for k,b in d['head'].items() if b['refusal'] and not d['main'][k]['refusal']][:2])
print('tracked',len(set(r['file'] for r in tabin('tracked_lofts'))))
print('trial and main steps, generated E')
q={b: {(r['name'],r['wall']):r for r in tabin('walls') if r['build']==b} for b in labels}
for b in labels:
 print(b,collections.Counter((r['family'],r['written']==q[b][r['name'].rsplit('-',1)[0],str(int(r['name'].rsplit('-',1)[-1])/10)]['written']) for r in tabin('worker_shells') if r['build']==b and r['family']!='proof'))
