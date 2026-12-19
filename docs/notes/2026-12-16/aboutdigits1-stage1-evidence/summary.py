import os,collections,pathlib,json,re
p=pathlib.Path(__file__).parent
paths=(p/'paths').read_text().splitlines()
rows=[l.strip().split('\t') for l in open(p/'inventory.tsv') if l.split('\t')[3] not in ('union','intersect')]
for kind in ('IN','OUT'):
 for final in ('AP','EX','ERR','*'):
  a=[x for x in rows if x[0]==kind and x[5] in (final,) or final=='*' and x[0]==kind]
  print(kind,final,len(a),len(set(x[1] for x in a)),collections.Counter(x[3] for x in a))
for x in ['AP','EX']:
 a=[r for r in rows if r[0]=='IN' and r[5]==x and r[3]!='circular']
 print('without circular',x,len(a),len(set(r[1] for r in a)))
print('any inputs',len(set(x[1]for x in rows if x[0]=='IN' and x[3]!='circular')))
print('all',len(rows),len(set(x[1]for x in rows)),'all approximate',len(set(x[1]for x in rows if x[5]=='AP')))
print('all-ap-direct-stock',len(set(x[1]for x in rows if x[0]=='IN' and x[5]=='AP' and x[4].startswith('AP'))))
print('IN and OUT',len(set(x[1]for x in rows if x[0]=='IN')&set(x[1]for x in rows if x[0]=='OUT')))
print('AP',collections.Counter(x[4] for x in rows if x[0]=='IN' and x[5]=='AP'))
print('recorded',[r for r in rows if r[1] in open('tools/gate/volumes.txt').read()])
print('recorded filenames',sum(' | 'in l and not l.startswith('#') for l in open('tools/gate/volumes.txt')))
print('status',collections.Counter(l.split('\t')[3]for l in open(p/'corpus.tsv') if len(l.split('\t'))>3))
seen={}
for l in open(p/'verified.txt'):
 key,rest=l.split(' ',1)
 try:q=json.loads(rest);seen[key]=q['measure']
 except:print('not ui',l)
for x in rows:
 if x[5]=='ERR':continue
 name='stock'+str(paths.index(x[1]))+'-'+x[2]
 if name not in seen:
  if x[0]=='IN':print('not verified',name)
  continue
 val=seen[name]
 if x[5]=='AP' and ('about' not in val or ('unavailable' not in val and float(val.split()[-2])!=float(x[6]))):print('unexpected',name,val,x[6])
print('verified',len(seen))
print('quits',len(open(p/'quits').readlines()),[l for l in open(p/'quits') if '0 True' not in l])
