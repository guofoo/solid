from pathlib import Path
import os,re,csv,collections,ast,resource
resource.setrlimit(resource.RLIMIT_CPU,(15,15))
s=Path(os.environ['S'])
d=s.parent
def rows(name,token):
    return [x.split('\t')[1:] for x in (s/f'probe_{name}.out').read_text().splitlines() if x.startswith(token+'\t')]
def write(name,head,data):
    with (s/name).open('w') as out:
        print(head.replace(' ','\t'),file=out)
        for row in data: print(*row,sep='\t',file=out)
track=rows('tracked','TRACK')
write('tracked.tsv',(d/'K-tracked.tsv').read_text().splitlines()[0],track)
print('match', (s/'tracked.tsv').read_bytes()==(d/'K-tracked.tsv').read_bytes(),collections.Counter((r[2],r[3]) for r in track))
mixed=rows('mixed','DRILL')
write('mixed.tsv','slope wall K handV handA rawV rawA dV dA endpoints',mixed)
for flag in ['false','true']:
    rr=[r for r in mixed if r[2]==flag]
    print(flag,len(rr),[max(abs(float(x[i])) for x in rr) for i in (7,8)],collections.Counter(x[9] for x in rr))
data=rows('figures','ROW')
names=[x.split('\t')[0] for x in (d/'cases.tsv').read_text().splitlines()]
names.insert(9,names.pop())
assert len(names)==70
base=dict((r['name'],r) for r in csv.DictReader((d/'base.tsv').open(),delimiter='\t'))
flags=collections.defaultdict(list)
for l in (s/'display_off.out').read_text().splitlines():
    if l.startswith('Case {'):
        case,note=l[7:].split(' } ',1)
        fields=[x.split(': ')[1] for x in case.split(', ')]
        flags[(fields[0],*map(float,fields[1:]))].append(note)
fig=[]
off=[]
i=-1
for r in data:
    if r[7]=='new': i+=1
    n=names[i]
    assert abs(float(base[n]['planeV'])-float(r[8]))<1e-5,(n,r)
    fig.append([n]+(r if len(r)==18 else r[:11]+['']*7)+[r[11] if r[10]=='refused' else ''])
    if r[7]=='new':
        f=flags.get((r[0],*map(float,r[1:7])),[])
        off.append(['reduction' if i<50 else 'related',n,'red' if f else 'pass',base[n]['route'],r[10],' | '.join(f)])
assert i==69 and len(fig)==74
print('takeout',collections.Counter((r[0],r[2]) for r in off),len(flags))
print('pass',[r[1] for r in off if r[2]=='pass'])
print('seam only',[r[1] for r in off if r[5].startswith('missing')])
print('exact',[(sum(len(ast.literal_eval(r[18])) for r in fig if r[11]=='exact' and r[8]=='new')),max(x for r in fig if r[11]=='exact' and r[8]=='new' for x in ast.literal_eval(r[18]))])
write('figures.tsv','case shape slope wall inset length width height entry handV handA route rawV rawA writtenV writtenA stepV stepA nearest_mm refusal',fig)
write('takeout.tsv','set case test_off route_off route_on failure',off)
