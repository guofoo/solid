from tables import *
from walls import rect
def details():
 o=tab('worker_shells','name family build exact mesh doubt written step refused hand holds')
 for b in labels:
    for g in ['proof','E2','E7']:
        if not Path(f'{b}-{g}.log').exists():continue
        for (n,k),r in data(b,g).items():
            if k!='worker':continue
            _,f,count,l,j=n.replace('proof-','').split('-')
            h=rect(int(f),int(count),int(l),int(j)/10)
            o.writerow([n,g,b,*rec(r),h,'-' if b=='main' or r[0]=='ERR' else abs(round(float(r[7]),3)-h)<=float(r[8])])
 a,b=(data(build,'B') for build in labels)
 print('repeat problems',[(build,r) for build in labels for r in logs(build,'B') if r[0]=='REPEAT' and r[-1]!='true'])
 for r in logs('head','limits'):
    if r[0]!='LIMIT':continue
    n=r[1];ks=[(n+'-'+str(j),'wall') for j in range(2,32)]
    print(n,r[2],a[n,'stock'][4],b[n,'stock'][4],sum(a[k][0]=='ROW' for k in ks),sum(b[k][0]=='ROW' for k in ks),[k[0].split('-')[-1] for k in ks if a[k][0]=='ROW' and b[k][0]=='ERR'],sum(a[k]!=b[k] for k in ks))
 for build,d in zip(labels,[a,b]):
    print(build,'tilt4',rec(d['tilt4','worker']))
    print('about',rec(d['about-8','wall']),rec(d['about-18','wall']))
    print('over',[(k[0],r[4]) for k,r in d.items() if k[1]=='wall' and r[0]=='ROW' and float(r[4])>22000])
    print('failed',len([r for k,r in d.items() if k[1]=='wall' and r[0]=='ERR']))
    print('about diff',sum(a[k]!=b[k] for k in a if k[0].startswith('about')))
if __name__=='__main__':details()
