import os,csv,sys
p=os.environ['D']+'/'+sys.argv[1]+'/pocket-audit.tsv'
rows=[r for r in csv.DictReader(open(p),delimiter='\t') if r['key'].endswith('-final')]
assert len(rows)==11
bad=[r['key'] for r in rows if r['result']=='wrong' or r['key'].startswith('pocket-chamfer--') and r['result']!='right' or float(r['key'].split('chamfer-')[1].split('-final')[0])>0 and r['route']=='refused']
print('11 sizes,',len(bad),'bad:',bad)
assert not bad
