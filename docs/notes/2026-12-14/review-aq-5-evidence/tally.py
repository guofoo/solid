import os,pathlib,re
v=pathlib.Path(os.environ['V'])
ws={}; errors=[]
for f in v.glob('*.log'):
 s=f.read_text(errors='replace')
 a=re.findall(r'^window (.*) (\d+)$',s,re.M);b=re.findall(r'^exited (\d+) (\d+) (\d+)$',s,re.M)
 if a or b:
  ws[f.stem]=len(a)
  if [i for _,i in a]!=[i for i,*r in b] or any(k!='0' or l!='1' for _,k,l in b):errors.append(f)
t={e[1]:int(e[3]) for e in [a.split('\t') for a in (v/'runs.tsv').read_text().splitlines()[1:]]}
print('sessions',sum(ws.values()),'mismatches',errors,'seconds',sum(t[k] for k in ws))
for k,n in sorted(ws.items()):print(k,n,t[k])
