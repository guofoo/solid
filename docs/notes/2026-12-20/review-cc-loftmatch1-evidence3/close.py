from tables import *
from walls import raw
from math import dist
def tabin(p):return list(csv.DictReader(open(p+'.tsv'),delimiter='\t'))
print('boundary',collections.Counter((r['main'],r['head'],r['old_corner']=='-',r['bytes_equal']) for r in tabin('boundary')))
print('nearest refused',min(float(r['distance']) for r in tabin('boundary') if r['main']=='True' and r['head']=='False'))
print('class',collections.Counter(r['classification'] for r in tabin('class')))
print('D',collections.Counter((r['build'],r['exact']) for r in tabin('final')))
for b in labels:
 a=data(b,'D')
 print(b,collections.Counter((r[1],r[3],bool(r[4])) for r in logs(b,'D') if r[0]=='STATUS'))
 print('worker and direct disagreements',[n for (n,k),r in a.items() if k=='final' and (a[n,'worker'][0]!='ROW' or a[n,'worker'][7:9]!=r[7:9])][:12])
 print('limits',collections.Counter((r['bits'],r['repeat'],r['holds']) for r in tabin('limits') if r['build']==b))
 print('tracked',collections.Counter((r['isLoft'],r['exact'],r['rawEqual']) for r in tabin('tracked_lofts') if r['build']==b))
 print('limits failed',[(r['case'],r['wall']) for r in tabin('limit_walls') if r['build']==b and r['refusal']])
 print('shell proof',[(n,rec(r)[3]) for (n,k),r in data(b,'proof').items() if k=='worker'])
w=tabin('walls')
print('same step count',collections.Counter((r['build'],r['wrong_step']) for r in w))
for b in labels:
 print(b,'max stock err',max(abs(float(r['stock'])-float(r['integral'])) for r in w if r['build']==b),'stock vs ruled',max(abs(float(r['stock'])-float(r['hand_ruled'])) for r in w if r['build']==b))
 print(b,'holds stock ruled',sum(abs(float(r['stockWritten'])-float(r['hand_ruled']))>float(r['stockStep'])+1e-7 for r in w if r['build']==b))
 print('written equal or over',sum(float(r['written'])==float(r['stockWritten']) for r in w if r['build']==b and r['written']),sum(float(r['written'])>float(r['stockWritten']) for r in w if r['build']==b and r['written']))
 print('same or decreasing written',sum(float(r['written'])<=float(p['written']) for r,p in zip(w[1:],w) if r['name']==p['name'] and r['build']==b and r['written'] and p['written']))
print('failures',collections.Counter(r['name'] for r in w if r['wrong_step']=='True'))
old={(r['name'],r['wall']):r for r in w if r['build']=='main'}
bad=[old[r['name'],r['wall']] for r in w if r['wrong_step']=='True' and r['build']=='head']
print('old written beyond bounds',sum(float(r['written'])-float(r['step'])>float(r['lower']) or float(r['written'])+float(r['step'])<float(r['upper']) for r in bad))
print('old written outside new hand',[(r['name'],r['wall']) for r in bad if abs(float(r['written'])-float(r['rectHand'] or 0))>float(r['step'])][:5])
print('non-increasing errors',[(r['name'],r['wall']) for r in w if r['non_increasing']=='True'])
o=tab('threshold','case class max_mm same_indices main_tags trial_tags sameRounded1e9 writtenMoves refusals')
for g in ['B','tight']:
 a,b=(data(label,g) for label in labels)
 for r in logs('head','limits' if g=='B' else 'tight'):
    if r[0]!='LIMIT':continue
    n=r[1];ks=[(n+'-'+str(j),'wall') for j in range(2,32)]
    if r[2]!='ordered':continue
    print('BEGIN',n,flush=True)
    p,q=[f'{l}-{n}.raw' for l in labels]
    (v,f),(w,t)=map(raw,(p,q))
    rounded=lambda v:[[int(math.copysign(math.floor(abs(x*1e9)+.5),x)) for x in pt] for pt in v]
    result=[n,r[2],max(map(dist,v,w)),f==t,*[int.from_bytes(Path(s).read_bytes()[16:24],'little') for s in (p,q)],rounded(v)==rounded(w),sum(rec(a[k])[3:5]!=rec(b[k])[3:5] for k in ks),sum('ERR' in [a[k][0],b[k][0]] for k in ks)]
    o.writerow(result);print(result)
