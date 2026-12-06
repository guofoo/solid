import json,sys,glob,os
C=sys.argv[1]
srcs=sorted(glob.glob(C+'/t-stored-*.solid'))+sorted(glob.glob(C+'/t-line-*.solid'))[:6]
n=0
for i,f in enumerate(srcs):
    d=json.load(open(f))
    k=3.7 if i%2 else 0.41
    for it in d['items']:
        s=it.get('sketch')
        if not s: continue
        for p in s['points']: p['at']=[p['at'][0]*k+1.25, p['at'][1]*k-2.5]
        for c in s['curves']:
            if 'radius' in c: c['radius']*=k
        for c in s['constraints']:
            if 'value' in c and c['type'] not in ('angle',): c['value']*=k
        s['constraints'].reverse()
    for it in d['items']:
        if 'extrude' in it: it['extrude']['height']*=k
    out=C+'/y-'+os.path.basename(f)
    json.dump(d,open(out,'w'),indent=2); n+=1
print(n)
