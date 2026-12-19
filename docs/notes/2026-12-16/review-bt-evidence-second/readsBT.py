import csv,pathlib,os,json
R=pathlib.Path(os.environ['REVIEW'])
with (R/'readings.tsv').open('w') as f:
 t=csv.writer(f,delimiter='\t')
 t.writerow(['case','key','typed','field','status','caption','Properties','saved change','whole document'])
 for name,tag,k,x,v,s,d in csv.reader((R/'edits.tsv').open(),delimiter='\t'):
  nodes=json.loads((R/name/(tag+'.json')).read_text())
  tree=[n.get('name') for n in nodes if 'object_list' in n['path']and n['role']=='button']
  ps=[(n.get('name'),n.get('value') or n.get('text')) for n in nodes if 'property_scroll' in n['path'] and n['role'] in ['static_text','button','text_field']]
  file=R/name/(tag+'.solid')
  assert file.exists()
  t.writerow([name,k,x,v,s,tree,ps,d,str(file.relative_to(R))])
