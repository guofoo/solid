import sys, collections, re
R='/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ea/tables/'
def load(t):
    d={}
    for k in range(4):
        for l in open(f'{R}tracked-{t}-{k}.tsv'):
            f=l.rstrip('\n').split('\t')
            key=(f[0],f[1])
            cpu=float(re.search(r'cpu=([\d.]+)',l).group(1)) if 'cpu=' in l else None
            body='\t'.join(x for x in f[2:] if not x.startswith('cpu='))
            d[key]=(body,cpu)
    return d
T=load('trial'); B=load('base')
rep=set(open('/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ea/logs/tracked-rep.txt').read().split())
print('roots trial',len(T),'base',len(B),'files',len({k[0] for k in T}))
same=sum(1 for k in T if k in B and T[k][0]==B[k][0]); print('identical rows',same)
diff=[k for k in T if k in B and T[k][0]!=B[k][0]]
print('differ',len(diff)); [print(' ',k,'\n   T',T[k][0][:200],'\n   B',B[k][0][:200]) for k in diff[:30]]
print('only trial',[k for k in T if k not in B][:5],'only base',[k for k in B if k not in T][:5])
pr=[k for k in T if k[0] in rep]; print('pattern/mirror files rows',len(pr),'files',len({k[0] for k in pr}),'identical',sum(1 for k in pr if k in B and T[k][0]==B[k][0]))
st=collections.Counter(T[k][0].split('\t')[0] for k in T); print('states trial',dict(st))
# CPU top 20 by base cpu
rows=sorted([k for k in T if k in B and T[k][1] is not None and B[k][1] is not None], key=lambda k:-B[k][1])
print('top20 cpu base vs trial'); tb=tt=0
for k in rows[:20]:
    tb+=B[k][1]; tt+=T[k][1]; print(f'  {k[0]}#{k[1]}  base {B[k][1]:.3f}  trial {T[k][1]:.3f}  ratio {T[k][1]/B[k][1]:.3f}')
print(f'  top20 sum base {tb:.2f} trial {tt:.2f}')
ab=sum(B[k][1] for k in rows); at=sum(T[k][1] for k in rows); print(f'all rows cpu base {ab:.2f} trial {at:.2f} ratio {at/ab:.3f}')
pb=sum(B[k][1] for k in rows if k[0] in rep); pt=sum(T[k][1] for k in rows if k[0] in rep); print(f'pattern/mirror rows cpu base {pb:.2f} trial {pt:.2f} ratio {pt/pb:.3f}')
