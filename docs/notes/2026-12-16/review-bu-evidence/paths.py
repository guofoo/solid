import os,subprocess as sp,json,re
from pathlib import Path
p=Path(os.environ['REVIEW'])
out=open(p/'requests','w');audit=open(p/'scan-record','w')
paths=sp.check_output(['git','grep','-il','"shell"[[:space:]]*:','--',':!vendor',':!*.rs',':!*.md',':!*.sh'],text=True).splitlines()
for name in paths:
 try:
  d=json.load(open(name))
  for item in d['items']:
   if 'shell' in item:print(name,item['id'],sep='\t',file=out)
 except Exception as ex:print(name,ex,file=audit)
for f in sorted((p/'parts').glob('*.solid')):
 i=json.load(open(f))['items'][-1]
 print(f,i['id'],sep='\t',file=out)
