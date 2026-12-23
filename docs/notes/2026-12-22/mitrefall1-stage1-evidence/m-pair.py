from pathlib import Path
import csv,os,sys,re,collections as co
P=Path(os.environ['P'])
tags=sys.argv[1:]
def dump(name,rows,head=None):
    with (P/('m-'+name+'.tsv')).open('w') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n')
        if head:w.writerow(head)
        w.writerows(rows)
def read(tag,group):
    path=P/(tag+'_'+group+'.err')
    serial=co.Counter()
    planned={}
    cases={}
    test={}
    current=''
    lines=path.read_text().splitlines()
    if tag=='base' and group=='probe':lines+=(P/'rest_probe.err').read_text().splitlines()
    if group=="probe":lines+=(P/(tag+"_pocket.err")).read_text().splitlines()
    for line in lines:
        if 'PLAN\t' in line:
            key,t,v,a,c=line.split('PLAN\t')[-1].split('\t')
            planned[key]=[t,v,a,c]
        if 'CASE\t' in line:current=line.split('CASE\t')[-1]
        if 'MEAS\t' in line:
            s=line.split('MEAS\t')[-1].split('\t')
            assert len(s)==13,s
            name=s[0]
            serial[name]+=1
            if group=='probe':
                assert (current,s[1]) not in cases,(current,s)
                cases[current,s[1]]=s[2:]
            else:
                test[group,name,serial[name]]=s[1:]
        if 'TRACK\t' in line:
            x=line.split('TRACK\t')[-1].split('\t')
            assert x[2]!='-',x
            test[group,name,serial[name]][0]+=' '+x[0]+'#'+x[1]
    if group!='probe':return test
    result={}
    for key in planned:
        t,v,a,c=planned[key]
        for entry in ['new','cmd','mesh']:
            rec=cases.get((key,entry),['-','missing']+['-']*9)
            mode=rec[1]
            dv=da=sv=sa='-'
            status=mode
            if mode not in ['refused','missing']:
                if 'na' in rec[4:6]:status='withheld'
                else:
                    dv,da=float(rec[4])-float(v),float(rec[5])-float(a)
                    sv,sa=dv/float(rec[6]),da/float(rec[7])
                    status='inside' if abs(dv)<=float(rec[6])+1e-9 and abs(da)<=float(rec[7])+1e-9 else 'outside'
            result[key,entry]=[t,v,a,c]+rec+[dv,da,sv,sa,status]
    return result
head='path result rawV rawA writtenV writtenA stepV stepA errorV errorA sentence'.split()
hdr='trial case entry wall planeV planeA covered'.split()+head+'missV missA stepsV stepsA status'.split()
rows=[];counts=co.Counter()
allr={}
for tag in tags:
    table=read(tag,'probe')
    allr[tag]=table
    for (name,entry),row in table.items():
        rows.append([tag,name,entry]+row)
        counts[(tag,'F' if name[0]=='f' else 'generated',entry,row[4],row[5],row[-1],row[3])]+=1
    print(tag,len(table),co.Counter(r[-1] for r in table.values()),co.Counter(r[4] for r in table.values()))
    for label,part in [('F', [v for k,v in table.items() if k[0][0]=='f']),('covered',[r for r in table.values() if r[3]=='true'])]:
        print(label,co.Counter(r[-1] for r in part))
    print(co.Counter((r[4],r[-1]) for r in table.values()))
dump('matrix',rows,hdr)
for label,pred in [('outside',lambda r:r[-1]=='outside'),('replays',lambda r:r[1][0]=='f'),('unmeasured',lambda r:r[-1]=='missing')]:
    dump(label,[r for r in rows if pred(r)],hdr)
dump('counts',[list(k)+[n] for k,n in sorted(counts.items())], 'trial set entry path result status covered rows'.split())
trans=[];loss=[]
for t0,t1 in zip(['base','A','A','base','base'],['A','B','C','B','C']):
    if t1 not in tags:continue
    a,b=allr[t0],allr[t1]
    assert a.keys()==b.keys()
    ct=co.Counter()
    for k,x in a.items():
        y=b[k]
        ct[x[-1],y[-1]]+=1
        if x[-1]=='inside' and y[-1]!='inside':loss.append([t0,t1,*k,*x,*y])
        if x!=y:trans.append([t0,t1,*k,*x,*y])
    print(t0,t1,ct,'changed',sum(a[k]!=b[k] for k in a),'rescued',co.Counter((a[k][-1],b[k][-1]) for k in a if a[k][4]!='cutter' and b[k][4]=='cutter'))
h=['from','to','case','entry']+[prefix+x for prefix in ('before_','after_') for x in hdr[3:]]
dump('changes',trans,h);dump('lost',loss,h)
pairs=[];delta=[]
for g in ['engine','model','track']:
    available=[tag for tag in tags if (P/(tag+'_'+g+'.err')).exists()]
    if not available:continue
    data={tag:read(tag,g) for tag in available}
    print(g,{k:len(v) for k,v in data.items()})
    for k in sorted(set().union(*data.values())):
        pair=[data[tag].get(k,['missing']*12) for tag in available]
        if len(available)==len(tags):pairs.append([*k,*sum(pair,[])])
        for tag,b in zip(available[1:],pair[1:]):
            if pair[0]!=b:delta.append([tag,*k,*pair[0],*b])
print('paired changes',len(delta),co.Counter((x[0],x[1],x[2]) for x in delta).most_common(10))
hdr=lambda tags:['suite','test','ordinal']+[t+'_'+h for t in tags for h in ['entry']+head]
dump('paired',pairs,hdr(tags))
dump('paired-delta',delta,['trial']+hdr(['base','trial'])+['planeV','planeA'])
