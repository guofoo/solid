from data import *
import csv
s=json.load(open('stats.json'))
def fetch(path):
 d=collections.defaultdict(list)
 for row in list(csv.reader(open(path),delimiter='\t'))[1:]:d[tuple(row[:2])].append(row)
 return d
cuts=fetch('cuts.tsv');motion=fetch('movement.tsv')
def group(n):
 x=s[n];h=hand(n);c=x['c'];r=x['r'];t=float(h['t'])
 if c['gap']:return 'open'
 if c['why']=='OK':
  if r['why']=='OK':return 'pass'
  return 'stockD' if r['vol']>.99*float(h['stock']) else 'sheetD'
 if c['maxerr']>=.49*t:return 'gross'
 if r['area']>float(h['A'])*1.001:return 'flip'
 return 'drift'
if __name__=='__main__':
 for g in ['open','gross','stockD','sheetD','drift','flip']:
  names=[n for n in bad if group(n)==g]
  print(g,len(names))
  C=collections.Counter()
  for n in names:
   k='d' if g.endswith('D') else 'c';a=cuts[n,k];b=motion[n,k];t=float(hand(n)['t'])
   sh=max(float(v[3]) for v in b);fl=max(abs(float(v[6])) for v in b)
   label=max(int(u[4]) for u in a);lone=max(int(u[5]) for u in a);gap=max(int(u[3]) for u in a)
   C[(sh>=.49*t,label>0,lone>0,gap>0)]+=1
   if g in ['stockD','sheetD'] or (g=='gross' and sh<.49*t) or g=='drift':print(n,'shift',sh,'flip',fl,'label,lone,gap',label,lone,gap,'V ratio',s[n]['r']['vol']/float(hand(n)['V']))
  print(C)
