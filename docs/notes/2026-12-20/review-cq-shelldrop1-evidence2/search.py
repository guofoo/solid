import re,subprocess,os,collections
from pathlib import Path
D=Path(os.environ['D'])
pat=r'(^|[^0-9])(20[,_ ]?0(3[0145]|[24]0)|19[,_ ]?6(8[5689]|90)|19[,_ ]?700|20[,_ ]?000)([^0-9]|$)'
for name,rev in [('main','54dcd8fe'),('trial','8f79b3fd')]:
 raw=subprocess.run(['git','grep','-n','-I','-E',pat,rev,'--','.'],stdout=subprocess.PIPE).stdout.decode(errors='replace')
 (D/f'{name}_hits.txt').write_text(raw)
 hits=collections.Counter()
 with (D/f'{name}_G.tsv').open('w') as f:
  for line in raw.splitlines():
   if len(line.split(':',3))<4:continue
   _,path,n,l=line.split(':',3)
   for m in re.finditer(r'(?<![\d.])(?:20[_, ]?0(?:3[0145]|[24]0)|19[_, ]?6(?:8[5689]|90)|19[_, ]?700|20[_, ]?000)(?:\.\d+)?(?!\d)',l):
    num=float(re.sub('[,_ ]','',m[0]))
    if num==20000 and not re.search('plate|shelldrop|1968[58]|2003[04]',l,re.I):continue
    hits['notes' if path.startswith('docs/notes/') else path]+=1
    print(path,n,m[0],l[max(0,m.start()-55):m.end()+65],sep='\t',file=f)
 print(name,len(raw),hits.most_common(12))
