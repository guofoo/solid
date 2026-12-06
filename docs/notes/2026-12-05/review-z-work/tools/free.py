import json, ast
Z='/private/tmp/claude-501/s/283008210176/scratchpad/reviewZ'
rows=[l.rstrip('\n').split('\t') for l in open(Z+'/out-head/lists.tsv')]
def sketches(text):
    d=json.loads(text); out={}
    def walk(items):
        for it in items:
            sk=it.get('sketch')
            if sk: out[it['id']]=({p['id']:p['at'] for p in sk.get('points',[])},{c['id']:c.get('radius') for c in sk.get('curves',[]) if 'radius' in c})
    walk(d.get('items',[]))
    return out
nsk=0; nfree=0; moved=[]; same=0; freesk=0; radmoved=[]
cache={}
for r in rows:
    if r[1]!='opened' or len(r)<9: continue
    f,item=r[0],int(r[3]); nsk+=1
    fp=ast.literal_eval(r[7]); fr=ast.literal_eval(r[8])
    if not fp and not fr: continue
    freesk+=1
    safe=f.replace('/','__')
    if f not in cache:
        cache[f]=(sketches(open(Z+'/old/'+f).read()), sketches(open(f'{Z}/out-head/{safe}.1').read()), sketches(open(f'{Z}/out-main/{safe}.1').read()))
    o,h,m=cache[f]
    if item not in o: continue
    for p in fp:
        nfree+=1
        a,b,c=o[item][0].get(p),h[item][0].get(p),m[item][0].get(p)
        if a==b: same+=1
        else: moved.append((f,item,p,a,b,c==a, max(abs(x-y) for x,y in zip(a,b))))
    for cid in fr:
        a,b=o[item][1].get(cid),h[item][1].get(cid)
        if a!=b: radmoved.append((f,item,cid,a,b))
print('sketches',nsk,'with free points/radii',freesk,'free points',nfree,'bit-identical',same,'moved',len(moved))
moved.sort(key=lambda x:-x[-1])
for x in moved[:25]: print(x)
print('free radii moved',len(radmoved), radmoved[:10])
