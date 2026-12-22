import sys
from analyze import *
def write(name,rows):
 with open(S/(name+'.tsv'),'w') as f:
  w=csv.writer(f,delimiter='\t',lineterminator='\n')
  w.writerows(rows)
proof=[['run','stock','width','route','hand_or_limit','value','doubt','raw','readable','mesh_unmeasured','sentence','faces','edges','vertices','unmeasured','body_tol']]
for run in ['baseline-split','edge-split','factor-move','direct-move','half-band','factor-band','edge-band','limit-grid','precise-band','precise-width','K-band','K-width','merge-band','merge-width']:
 for row in parse(run):proof.append([run,*row])
write('line',proof)
for g in ['band','width']:
 data=list(csv.DictReader(open(S/(g+'.tsv')),delimiter='\t'))
 if g=='band':
  hdr=list(data[0])
  write('primary',[hdr]+[[r[k] for k in hdr] for r in data if r['case'].split()[2:5]==['200','20','1.5']])
 base={r['case']:r for r in data if r['tree']=='base'}
 for tree in dict.fromkeys(r['tree'] for r in data):
  if tree=='base':continue
  errors=[r for r in data if r['tree']==tree and r['kind']=='fit' and r['covered']!='yes']
  print(tree,g,'fit misses by case',collections.Counter((r['case'].rsplit(' ',1)[0],r['route']) for r in errors))
  if g=='band':
   for r in data:
    if r['tree']==tree and r['case'].split()[2:5]==['200','20','1.5'] and r['size']=='1.49999':print(tree,r['case'],r['route'],r['value'],r['doubt'],r['written'])
  if tree in ['Ffinal','Dfinal']:
   swept=[['case','size','displacement','pre_area','pre_volume','swept','base_doubt','swept_over_doubt']]
   for l in (S/(tree+'-'+g+'.out')).read_text().splitlines():
    if l.startswith('BEGIN '):weld=None
    if l.startswith('WELD '):weld=l.split()[1:]
    if l.startswith('ENDROW') and weld:
     key=l.split('\t')[1];z=base[key];e=z['doubt']
     swept.append([key,*weld,e,'-' if e=='-' else float(weld[-1])/float(e)])
   write(tree+'-charge-'+g,swept)
   print('swept less than known doubt',sum(r[-1]!='-' and r[-1]<=1 for r in swept[1:]))
