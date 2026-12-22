from pathlib import Path
import csv,math,collections
def tab(p,fields):
 o=csv.writer(open(p+'.tsv','w'),delimiter='\t');o.writerow(fields.split());return o
def logs(tag,s):
 for r in csv.reader(open(tag+'-'+s+'.log'),delimiter='\t'):
    if r:yield r
labels=['main','head']
def data(b,g):
 return {(r[1],r[2]):r for r in logs(b,g) if r[0] in ('ROW','ERR')}
def rec(a):
 if a is None:return ['']*5+['unavailable']
 if a[0]=='ERR':return ['']*5+[a[3]]
 return [a[3],a[4],a[6],round(float(a[7]),3),a[8],'']
def run():
 o=tab('class','case main_points main_faces trial_points trial_faces classification')
 a={r[1]:r[3:] for r in logs('main','A') if r[0]=='CLASS'}
 c=collections.Counter()
 for r in logs('head','A'):
    if r[0]=='CLASS':o.writerow([r[1],*a[r[1]],*r[3:],r[2]]);c[r[2]]+=1
 print('A',c)
 o=tab('limits','case build bits repeat hand mesh written step holds finalRoute finalMesh finalDoubt finalWritten finalStep error')
 w=tab('limit_walls','case wall build exact volume doubt written step refusal')
 for b in labels:
    d={**data(b,'B'),**data(b,'tight')}
    for r in [*logs(b,'B'),*logs(b,'tight')]:
        if r[0]!='REPEAT':continue
        n=r[1];x=float(n.split('-',2)[-1]);h=22500
        if 'angle' in n:h=7500*(2+math.cos(math.radians(x)))
        if 'width' in n:h+=375*x
        if 'shear' in n:h+=187.5*x
        bits=Path('main-'+n+'.raw').read_bytes()==Path('head-'+n+'.raw').read_bytes()
        a=d[n,'stock'];wr=round(float(a[7]),3)
        o.writerow([n,b,bits,r[2],h,a[4],wr,a[8],abs(wr-h)<=float(a[8]),*rec(d.get((n,'worker')))])
    for (n,k),a in d.items():
        if k=='wall':
            key,j=n.rsplit('-',1)
            w.writerow([key,int(j)/10,b,*rec(a)])
 o=tab('coarse','case stage build exact volume doubt written step refusal')
 for b in labels:
    for key,r in data(b,'five').items():o.writerow([*key,b,*rec(r)])
 o=tab('all_parts','file lofts items main_canonical head_canonical')
 p=tab('tracked_lofts','file item isLoft rawEqual build exact volume doubt written step refusal')
 part={r[1]:r for r in logs('head','C') if r[0]=='PART'}
 d={b:data(b,'C') for b in labels}
 for r in logs('main','C'):
    if r[0]=='PART':o.writerow([*r[1:],part[r[1]][4]])
    if r[0]=='ITEM':
        n=r[2];same='-'
        if r[3]=='true':same=Path('main-'+n+'.raw').read_bytes()==Path('head-'+n+'.raw').read_bytes()
        for b in labels:p.writerow([r[1],n,r[3],same,b,*rec(d[b].get((n,'worker')))])
 o=tab('final','file build exact volume doubt written step refusal')
 for b in labels:
    for g in ['C','B','tight','five','D','large','proof']:
        for (n,k),r in data(b,g).items():
            if k=='worker':o.writerow([n,b,*rec(r)])
 o=tab('chamfer_class','file build exact volume doubt written step refusal trial_hand within_step')
 for b in labels:
    for (n,k),r in data(b,'D').items():
        if k!='worker' or not n.startswith(('slope-e','tilt-e','broken-e')) or '-chamfer' not in n:continue
        hand=15000-math.sqrt(725)/8-(100 if n.endswith('cut') else math.pi/2 if n.endswith('hole') else 0)
        o.writerow([n,b,*rec(r),hand,abs(round(float(r[7]),3)-hand)<=float(r[8]) if b=='head' else '-'])
if __name__=='__main__':run()
