from report_tables import *
m=tsv('margins_faces')
rows={tuple(r[:5]):r for r in m}
out={}
for r in log('bounds'):
 if r[0]=='CELL':cell=[str(float(r[1])),str(float(r[2])),r[3]]
 if r[0]=='BOUND':
  key=tuple(cell+[r[1],'inner' if float(r[2]) else 'outer'])
  out[key]=rows[key]+r[3:]
print('certs',len(out),'no cyl',len(rows.keys()-out.keys()))
for i in [-2,-1]:
 print('max',max((float(r[i]),k) for k,r in out.items()),sum(float(r[i])>(5e-7 if i==-2 else 5e-11) for r in out.values()))
save('certificates','w sag open face role kind samples measured_d measured_a candidate_d candidate_a budget_d budget_a full_d full_a',list(out.values()))
