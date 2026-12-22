import os,sys,collections,csv
from pathlib import Path
os.chdir(Path(__file__).parent)
def rows(f):
 a={};case=''
 for line in open(f+'.log'):
  if 'LABEL\t' in line: case=line.split('LABEL\t')[1].strip()
  if 'REC\t' in line:
   name,r=line.rstrip().split('REC\t',1); key,*r=r.split('\t')
   if len(r)<2:continue
   if key in a:print('duplicate!',key)
   a[key]=[r if r[0]!='ERR' else ['ERR']+['']*8+[r[1],''],case or (name if name.endswith(' ') else ''),['','']]
   case=''
  if line.startswith('HAND\t'):
   h=line.strip().split('\t')
   a[key][2]=h[1:3]
   if len(h)>3:a[key][1]=h[3]
 return a
def compare(f1,f2):
 a,b=rows(f1),rows(f2)
 C=collections.Counter()
 with open(f2+'.tsv','w') as file,open(f2+'-changed.tsv','w') as change:
  def write(*cols,diff=True):
   print(*cols,sep='\t',file=file)
   if diff:print(*cols,sep='\t',file=change)
  write('key','row','handV','handA',*[s+k for s in ['old','new'] for k in 'Exact Volume Area V A StepV StepA ErrorV ErrorA ReadV ReadA'.split()],'changes')
  for key,(r,n,h) in a.items():
   if key not in b:continue
   C['paired']+=1
   s,name,hand=b[key];d=[]
   if r[0]=='ERR' or s[0]=='ERR':
    if r[0]!=s[0]:d.append('lost' if s[0]=='ERR' else 'gain')
    elif r[9]!=s[9]:d.append('words')
   else:
    C['both']+=1
    if r[0]!=s[0]:d.append('route')
    if r[1:5]!=s[1:5]:d.append('figure')
    if r[9:]!=s[9:]:d.append('read')
    for j in (5,6):
     if float(r[j])<float(s[j]):d.append('coarserVA'[0:7]+'VA'[j-5])
     if float(r[j])>float(s[j]):d.append('finer'+'VA'[j-5])
    if d and not h[0] and not hand[0]: d.append('needhand')
   C.update(d)
   if d:C['changed']+=1
   write(key,n or name,*(h if h[0] else hand),*r,*s,','.join(d),diff=bool(d))
 print(f1,f2,len(a),len(b),C)
if __name__=='__main__':
 for pair in sys.argv[1:]:compare(*pair.split(':'))
