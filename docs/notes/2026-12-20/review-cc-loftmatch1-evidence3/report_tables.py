import csv,math,collections,os,json
from pathlib import Path
def records(label):
 rows=list(csv.reader(open(label+'.log'),delimiter='\t'))
 return ({r[1]:r for r in rows if r and r[0]=='ROW' and r[2]=='final'},{r[2]:r for r in rows if r and r[0]=='STATUS'})
main=records('main');head=records('head')
def table(name,tags):
 out=csv.writer(open(name+'.tsv','w'),delimiter='\t')
 out.writerow('name build mesh value doubt written step faces reference byte_equal refusal'.split())
 for n,h in tags:
    for label,(r,s) in zip(['main','head'],[main,head]):
        a=r.get(n)
        out.writerow([n,label,*([a[4],a[5],a[6],round(float(a[7]),3),a[8],a[10]] if a else ['-']*6),h,s[n][3],s[n][4]])
bare=20*(400+280+196+196+140+100)/3
table('faces',[('threeSq',bare)]+[('C-'+end+'-'+act,bare-math.pi/2 if act=='hole' else 'refusal') for end in ['low','high'] for act in ['hole','shell']]+[('C-crease','refusal')])
r=.5;d=25/54
loss=2*(math.pi*r*r-r*r*math.acos(d/r)+d*math.sqrt(r*r-d*d))
table('shell_hole',[('tilt-shell',15000-18*24*(29.6-2*math.sqrt(1.16))),('slope-hole',15000-loss)])
table('replay',[(name+'-'+act,ref[i]) for name,ref in [('R30_0_20',[22046.15794,22044.439498]),('turnedRect',[14827.982658,14826.102574])]+[(s,[15000-.25*(1-math.pi/4)*math.sqrt(725),15000-.125*math.sqrt(725)]) for s in ['broken','slope','tilt']] for i,act in enumerate(['fillet','chamfer'])]+[('tiny',10160/3),('P100x4_2x2_0-aux',10160/3+2),('tilt-hole',15000-math.pi/2)])
def check(name):
 t=open(name+'.tsv').read(); print(t)
check('shell_hole');check('faces')
bad=collections.Counter()
for n,row in head[0].items():
 if n.split('-')[0] in ['broken','tilt','slope'] and '-e' in n and '-chamfer' in n:
    hand=15000-.125*math.sqrt(725)-(100 if n.endswith('cut') else math.pi/2 if n.endswith('hole') else 0)
    a=main[0][n]
    bad[n.split('-')[-1],abs(round(float(row[7]),3)-hand)>float(row[8]),abs(float(a[4])-round(float(a[7]),3))<=float(a[8])]+=1
print(bad)
a=list(csv.DictReader(open('boundary.tsv'),delimiter='\t'))
refused=[r for r in a if r['main']=='True' and r['head']=='False']
def point(n):
 j=json.load(open(Path(os.environ['AUTHOR'],'gen',n+'.solid')))
 return next(j['items'][-1][k]['edges'][0] for k in ('fillet','chamfer') if k in j['items'][-1])
ps={tuple(point(r['name'])) for r in refused}
print(len(ps),min(p[2] for p in ps),max(p[2] for p in ps),len(refused))
print('bad refusal',sum('no longer at the stored point' not in r['reason'] or r['body_unchanged']!='true' for r in refused))
print('CC statuses',sum(1 for n,s in head[1].items() if s[1]=='parts' and (s[4] or s[3]!='true' or s[10]!='[]')))
