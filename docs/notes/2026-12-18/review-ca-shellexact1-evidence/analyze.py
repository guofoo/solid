import os,re
from pathlib import Path
root=Path(os.environ['REVIEW'])
def table(mode):
 out={};gaps=[];maps=[]
 for s in (root/(mode+'.log')).read_text().splitlines():
  if s.startswith('GAP '):
   g=[float(x) for x in re.findall(r'Some\(([^)]+)\)',s)]
   if len(g)==2:gaps.append(g)
  if s.startswith('MAP '):maps.append(s[4:])
  if s.startswith('ROW '):
   lab=s.split()[1]
   out[lab]=(s.split('] ')[1]+']',s.split('err ')[1].split(' None')[0],maps,gaps)
   maps=[];gaps=[]
 return out
allrows={a:table(a) for a in ['branchprobe','default','off','dense','skip']}
for lab in allrows['default']:
 b,a,c,d,e=[allrows[x][lab] for x in allrows]
 print(lab,'branch_default',a[0]==b[0],a[2],'off',c[0],c[1],c[2],'same_dense',c[0]==d[0],d[1],'skip',e[0],e[1],e[2])
 if d[3]:
  print('gaps',len(d[3]),max(x for x,y in d[3]),max(y for x,y in d[3]),max(y-x for x,y in d[3]))
