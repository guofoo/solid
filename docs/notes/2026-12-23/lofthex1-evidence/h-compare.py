import os,pathlib,csv,collections,sys
p=pathlib.Path(os.environ['P'])
def load(name):
 rows=list(csv.DictReader((p/('h-'+name+'.tsv')).open(),delimiter='\t'))
 assert len(set(r['id'] for r in rows))==len(rows)
 return {r['id']:r for r in rows}
a=load('baseline')
b=load(sys.argv[1])
for rows in [a,b]:
 counted=collections.Counter()
 errors=collections.Counter()
 for k,r in rows.items():
    group=k.split('/')[0]
    if group.isnumeric():group='loft'
    counted[(group,r['tool'],r['route'],r['within'],r['raw'])]+=1
    if r['route']=='refused':errors[r['error'][:54]]+=1
 print(counted);print(errors.most_common(10))
bad=[k for k,r in b.items() if r['within']=='false' or r['raw']=='false']
print('bad',len(bad),bad[:10])
lost=[k for k,r in a.items() if k in b and r['within']=='true' and b[k]['route']=='refused']
print('lost',len(lost),lost[:10])
with (p/'h-moves.tsv').open('w') as f:
 print('id','base','head','base written','head written','base raw','head raw',sep='\t',file=f)
 for k,r in b.items():
    l=a.get(k,{})
    print(k,l.get('route','-'),r['route'],l.get('within','-'),r['within'],l.get('raw','-'),r['raw'],sep='\t',file=f)
