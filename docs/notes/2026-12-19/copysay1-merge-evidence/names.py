import subprocess as sp, re,os
from collections import Counter
from pathlib import Path
dest=Path(os.environ['R'])
def git(*args): return sp.check_output(['git',*args])
def lines(rev):
 entries=git("ls-tree","-r",rev,"--","app","crates","tools").decode().splitlines()
 return {line.split('\t')[1]:line.split()[2] for line in entries if line.endswith('.rs')}
versions=['b9ad4151','cfb10d7c','HEAD']
trees=list(map(lines,versions))
blobs={k:None for t in trees for k in t.values()}
proc=sp.Popen(['git','cat-file','--batch'],stdin=sp.PIPE,stdout=sp.PIPE)
for k in blobs:
 proc.stdin.write((k+'\n').encode());proc.stdin.flush()
 size=int(proc.stdout.readline().split()[-1])
 data=proc.stdout.read(size).decode()
 assert proc.stdout.read(1)==b'\n'
 matches=re.findall(r'(?m)^\s*#\[test\]\s*(?:(?:#\[[^\n]*?\]|//[^\n]*)\s*)*(?:(?:pub(?:\(crate\))?|async|unsafe)\s+)*fn\s+(\w+)\s*\(',data)
 if 'fn $name()' in data and 'macro_rules! roots' in data:
  roots=re.search(r'roots!\(([^)]*)\);',data)[1]
  extra=re.findall(r'(\w+)\s*=>',roots)
  print('generated',extra)
  matches.extend(extra)
  assert len(extra)==7
 elif len(matches)!=len(re.findall(r'(?m)^\s*#\[test\]',data)):
  print('check',k,len(matches),[p for t in trees for p,v in t.items() if v==k][:1])
 blobs[k]=matches
proc.stdin.close()
assert proc.wait()==0
counts=[]
for rev,t in zip(versions,trees):
 c=Counter((p,name) for p,k in t.items() for name in blobs[k])
 counts.append(c)
 print(rev, sum(c.values()),'functions',len(c),'path/name pairs',len(set(n for p,n in c)),'different names')
 (dest/(rev+'.tsv')).write_text(''.join(p+'\t'+n+'\n' for p,n in sorted(c.elements())))
for rev,c in zip(versions,counts):
 print('missing from',rev, list((c-counts[-1]).elements()))
print('extra',list((counts[2]-(counts[0]|counts[1])).elements()))
