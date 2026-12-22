from analyze import *
orig=list(csv.DictReader(open(S/'notes/dd2/width3.tsv'),delimiter='\t'))
for case in ('stock','reopen','cuts','all'):
 b=[r for r in orig if (case=='all' or r['case'].startswith(case) or (case=='cuts' and r['case'][0].isdigit())) and float(r['trial_target'])>0]
 print(case,len(b),collections.Counter(r['trial_route'] for r in b),sum(r['trial_value']!='-' and abs(float(r['trial_target'])-float(r['trial_value']))>float(r['trial_doubt']) for r in b))
print('differences from reviewer')
for o,record in zip(orig,parse('base-width')):
 key,w,r,t,v,e,raw,read,u,msg,*b=record
 if key!=o['case'] or r!=o['trial_route'] or v!='-' and abs(float(v)-float(o['trial_value']))>1e-9:print(key,o['case'],r,o['trial_route'],v,o['trial_value'])
bad=[]
for row in parse('base-width'):
 k,w,r,t,v,e,raw,read,u,msg,*b=row
 if float(t)>0 and abs(float(t)-float(v))>float(e):bad.append((k,abs(float(t)-float(v)),float(e),b))
print(len(bad),len([x for x in bad if not x[0].startswith('reopen')]))
for x in sorted(bad,key=lambda x:x[1])[:8]:print(x)
for lim in [0.,0.0001,0.0005,0.001]:
 print(lim, sum(v>lim and not k.startswith("reopen") for k,v,e,b in bad),sum(v>lim for k,v,e,b in bad))
