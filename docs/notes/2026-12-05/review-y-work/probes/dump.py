import json,sys
for f in sys.argv[1:]:
  print('==',f.split('/')[-1])
  d=json.load(open(f))
  print('version',d.get('version'))
  for it in d['items']:
    s=it.get('sketch')
    if not s:
      print(it['name'], {k:v for k,v in it.items() if k not in ('position','rotation','color','visible','name','id')}); continue
    print(it['name'])
    for k in ('points','curves','constraints'):
      for x in s.get(k,[]): print('  ',k[:-1],{a:b for a,b in x.items()})
    for k in s:
      if k not in ('points','curves','constraints','plane','support'): print('  ',k,s[k])
