import csv,sys,os
from collections import Counter
from pathlib import Path
os.chdir(os.environ['P'])
def table(tag,header,rows):
 with open(tag+'.tsv','w') as out:
    w=csv.writer(out,delimiter='\t',lineterminator='\n')
    w.writerow(header.split())
    w.writerows(rows)
def read(tag):
 rows=[]
 for l in open('rows_'+tag+'.err'):
    s=l.strip().split('\t')
    if s[0]=='CASE': cell=s[1:];n=m=h=j=w=b=0
    if s[0]=='WALL':w+=1
    if s[0].startswith('COST '):
        a,c,d,e=map(int,l.split()[1:]);n+=a;m+=c;h=d;j+=e
    if s[0]=='SUBTRACT':b+=1
    if s[0]=='ERR' or s[0]=='OK':
        if s[0]=='ERR': meas=['-']*7; state=s[1]
        else:
            meas=s[1:]
            state='ok'
            for i in [0,1]:
                if abs(float(meas[3+i])-float(cell[5+i]))>float(meas[5+i])+1e-9 or abs(float(meas[1+i])/float(cell[5+i])-1)>1e-6:state='miss'
        rows.append(cell+meas+[state,w,n,b,n+b,m,h,j,m+j])
 print(tag,len(rows),Counter(r[14] for r in rows))
 for a in sorted(set(r[0] for r in rows)):
    for b in sorted(set(r[1] for r in rows)):
        rr=[r for r in rows if r[:2]==[a,b]]
        print(a,b,Counter(r[14] for r in rr),Counter((r[7],r[15]) for r in rr))
 table('rows_'+tag,'stock step t both route expectedV expectedA exact rawV rawA V A stepV stepA result wall_layers erosion_tools cutter_tools total_tools dual_points per_hull sweep_points total_points',rows)
 for col in range(15,23):print(col,sum(r[col] for r in rows),min(r[col] for r in rows),max(r[col] for r in rows))
 return rows
for tag in sys.argv[1:]:read(tag)
