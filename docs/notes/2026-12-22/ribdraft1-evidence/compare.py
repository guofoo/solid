import csv,os,collections
from decimal import Decimal as D
from planes import Q,cases
from sweep import excess
os.chdir(os.environ['P'])
def rows(file):
    return csv.DictReader(open(file),delimiter='\t')
def save(name,rs):
    with open(name+'.tsv','w') as out:
        w=csv.DictWriter(out,rs[0].keys(),delimiter='\t',lineterminator='\n')
        w.writeheader()
        w.writerows(rs)
    print(name,len(rs),dict(collections.Counter((r['state'],r['assessment']) for r in rs)))
ref=dict(cases())
old={(r['id'],r['route']):r for r in rows('notes/r9_rib.tsv')}
base,stages,side,ctrl,sign=[],[],[],[],[]
for r in rows('engine.out'):
    i=r['id']
    key=i,r['route']
    for c in ("V","A"):
        if r[c]!="-": r[c]=format(float(r[c]),".3f").rstrip("0").rstrip(".")
    original=key in old
    post=i.endswith(':post') or i.startswith('wrap:rib:draft:')
    if original:
        o=old[key]
        for c in ('rawV','rawA','V','A','stepV','stepA'):
            r['old_'+c]=o['after_'+c]
        r['same_raw']=all(r[c]==o['after_'+c] for c in ['rawV','rawA'])
        r['same_written']=all(D(r[c])==D(o["after_"+c]) for c in ["V","A","stepV","stepA"])
    is_ctrl=original and not post
    refused=r['state']=='refused'
    have=i in ref
    target=ref.get(i)
    if post:
        t=Q(i.split(':')[3])
        dv,da=excess(t,'-0.03' in i)
        predict=target[0]-dv,target[1]+da
    ok=[]
    for j,c in enumerate('VA'):
        hand=D(r['hand'+c])
        f=D(target[j].show(20)) if have else hand
        r['planes'+c]=target[j].show() if have else '-'
        r['hand_minus_planes'+c]=str(hand-f) if have and hand.is_finite() else '-'
        r['raw_minus_planes'+c]=r['written_minus_planes'+c]='-'
        if post:
            r['sweep'+c]=predict[j].show(12)
            r['raw_minus_sweep'+c]='-'
        if not refused and (have or is_ctrl):
            meas=D(r['raw'+c])
            step=D(r['step'+c])
            if have:
                r['raw_minus_planes'+c]=str(meas-f)
                r['written_minus_planes'+c]=str(D(r[c])-f)
            ok.append(abs(D(r[c])-f)<=step)
            if post:
                r['raw_minus_sweep'+c]=str(meas-D(predict[j].show(20)))
        elif not have and not refused and not i.endswith(":sign"):raise ValueError(i)
    r['assessment']=('unsupported geometry' if not have and not is_ctrl else 'unexpected refusal') if refused else "sign control" if i.endswith(":sign") else ('both in step' if all(ok) else 'off '+''.join(c for c,b in zip('VA',ok) if not b))
    if original:
        (ctrl if is_ctrl else base).append(r)
    elif i.endswith(':draft'):stages.append(r)
    elif i.endswith(':sign'):sign.append(r)
    else:side.append(r)
print('same as r9 draft, raw and written',sum(r['same_raw'] for r in base),sum(r['same_written'] for r in base))
for r in stages:
    for k in base[0]:r.setdefault(k,'-')
for r in side:
    for c in ('V','A'):
        r.setdefault('sweep'+c,'-')
        r.setdefault('raw_minus_sweep'+c,'-')
save('replay',base)
save('stages',stages+base)
save('controls',ctrl)
save('sign',sign)
save('side',side)
for group in ('post','pre:stock','pre'):
    for n in (1,2):
        sub=[r for r in side if r['id'].endswith(f':{n}:{group}')]
        print(n,group,len(sub),collections.Counter(r['assessment'] for r in sub))
for group,rs in [('stages',stages),('draft',base),('side',side)]:
    for diff in ('raw_minus_sweep','hand_minus_planes','raw_minus_planes'):
        print(group,diff,[max((abs(D(r[diff+c])) for r in rs if r[diff+c]!='-'),default=None) for c in 'VA'])
