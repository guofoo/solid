import json,collections
R=collections.defaultdict(dict)
for l in open('results.jsonl'):
    r=json.loads(l); r['sketches']={n.replace(' (failed)',''):v for n,v in r.get('sketches',{}).items()}; R[r['label']][r['side']]=r
err=[(k,s) for k,v in R.items() for s,r in v.items() if 'error' in r]
print('errors',err)
fields=['open_rows','open_bar','rows','root_bar','root_panel','changed_on_disk','exit']
diff_open=[];diff_sel=[];diff_fin=[];same=0
for k in sorted(R):
    o,n=R[k].get('old',{}),R[k].get('new',{})
    d=[f for f in fields if o.get(f)!=n.get(f)]
    if d: diff_open.append((k,{f:(o.get(f),n.get(f)) for f in d}))
    for s in sorted(set(o.get('sketches',{}))|set(n.get('sketches',{}))):
        a,b=o.get('sketches',{}).get(s,{}),n.get('sketches',{}).get(s,{})
        sd={f:(a.get(f),b.get(f)) for f in ['select_bar','panel','edit_bar'] if a.get(f)!=b.get(f)}
        fd={f:(a.get(f),b.get(f)) for f in ['finish_bar','finish_rows','gone'] if a.get(f)!=b.get(f)}
        if sd: diff_sel.append((k,s,sd))
        if fd: diff_fin.append((k,s,fd))
print('parts',len(R),'sketch rows', sum(len(R[k].get('old',{}).get('sketches',{})) for k in R))
print('\n== at open (rows, bar, root answer, file unchanged):',len(diff_open))
for x in diff_open: print(x)
print('\n== a sketch row selected:',len(diff_sel))
for k,s,d in diff_sel:
    for f,(a,b) in d.items():
        if f=='panel': a,b=[x for x in a or [] if x not in (b or [])],[x for x in b or [] if x not in (a or [])]
        print(k,s,f,'| tag:',a,'| head:',b)
print('\n== Edit Sketch entered and left:',len(diff_fin))
for k,s,d in diff_fin:
    for f,(a,b) in d.items(): print(k,s,f,'| tag:',a,'| head:',b)
