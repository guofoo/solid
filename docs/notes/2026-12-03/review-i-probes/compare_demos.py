import os,json,collections
from pathlib import Path
o=Path(os.environ['O'])
for v in ['25','30','31','33']:
    print(v)
    for p in sorted((o/'current'/v).glob('*.solid')):
        q=o/'baseline'/v/p.name
        def read(p):
            return {i['name']:i['sketch'] for i in json.loads(p.read_text())['items'] if 'sketch' in i}
        base,cur=read(q),read(p)
        print(p.name,'same file',q.read_bytes()==p.read_bytes())
        for k,s in cur.items():
            r=base[k]
            def counts(s):return collections.Counter(x['type'] for x in s.get('constraints',[]))
            def structural(s):
                return [{a:b for a,b in c.items() if a!='id'} for c in s.get('constraints',[])]
            print(k, structural(s)==structural(r),'+',dict(counts(s)-counts(r)),'-',dict(counts(r)-counts(s)), 'shapes',len(r['outlines']),len(s['outlines']))
