import pathlib,collections,json
p=pathlib.Path(__file__).parent
paths=(p/'paths').read_text().splitlines()
allp=(p/'otherpaths').read_text().splitlines()
docs={}
for f in paths+allp:
 try:d=json.load(open(f))
 except:continue
 if isinstance(d,dict) and d.get('format')=='solid-document':
  docs[f]=d
print('other',set(docs)-set(paths))
print('paths',len(paths),'JSON',len(docs))
print(collections.Counter(x.split('/')[0] for x in docs))
print('json duplicates removed',len(set(json.dumps(d['items'],sort_keys=True) for d in docs.values())))
for k in ('loft','sweep'):
 a=[(f,[i['name'] for i in d['items'] if set(i)&set('fillet chamfer hole combine pattern mirror shell'.split())]) for f,d in docs.items() if any(k in i for i in d['items'])]
 print(k,len(a))
 for f,fin in a:
  if fin:print(f,fin)
print('checks',sum('checkpoints' in d for d in docs.values()))
print('prefixes',collections.Counter('/'.join(f.split('/')[:3]) for f in docs).most_common(24))
print('top keys',collections.Counter(k for d in docs.values() for k in d))
print('all invalid json',collections.Counter(f.split('.solid')[-1] for f in paths if f not in docs))
print('demo',[(f,len(d['items']))for f,d in docs.items() if f.startswith('demos/')])
