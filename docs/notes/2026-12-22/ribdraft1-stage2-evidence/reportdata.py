from pathlib import Path
import os, csv, collections
os.chdir(os.environ['P'])
def records(tag,head):
  return [s.split('\t')[1:] for s in Path(tag+'.err').read_text().splitlines() if s.startswith(head+'\t')]
def compare(name,head,key,fields):
 a,b=[records(name+'_'+side,head) for side in ['before','after']]
 print(name,len(a),len(b))
 def index(aa):
    keys=collections.Counter()
    for row in aa:
      q=tuple(row[:key]); keys[q]+=1
      yield (*q,keys[q]),row[key:]
 a,b=dict(index(a)),dict(index(b))
 with open(name+'2.tsv','w') as f:
    w=csv.writer(f,delimiter='\t',lineterminator='\n')
    w.writerow(fields.split()+['same'])
    for k in sorted(set(a)|set(b)):
        w.writerow((*k,*a.get(k,['-']*len(b.get(k,[]))),*b.get(k,['-']*len(a.get(k,[]))),a.get(k)==b.get(k)))
 print('changed',sum(a.get(k)!=b.get(k) for k in set(a)|set(b)))
 if name=='tracked': print(len(set(k[0] for k in a)),collections.Counter((k[2],v[0]) for k,v in a.items()))
compare('flat','FLAT',1,'case ordinal beforeV beforeA handV handA afterV afterA handV2 handA2')
compare('tracked','TRACK',3,'file item route ordinal before_exact beforeV beforeA after_exact afterV afterA')
def rows(tag):return list(csv.DictReader(open('rows_'+tag+'.tsv'),delimiter='\t'))
with open('steps.tsv','w') as f:
 w=csv.writer(f,delimiter='\t',lineterminator='\n')
 a,b=rows('base'),rows('after')
 fields=list(a[0])
 w.writerow(fields[:7]+[prefix+k for prefix in ['before_','after_'] for k in fields[7:]])
 assert len(a)==len(b)==600
 for x,y in zip(a,b):
    k=list(x.values());j=list(y.values())
    assert k[:7]==j[:7]
    w.writerow(k+j[7:])
 print('results',collections.Counter((x['result'],y['result']) for x,y in zip(a,b)))
 print('worst after',*[max(abs(float(x['raw'+c])-float(x['expected'+c])) for x in b if x['rawV']!='-') for c in 'VA'])
