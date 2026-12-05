from pathlib import Path
from collections import Counter
import re,sys
r=Path(__file__).resolve().parents[1]
cs=Counter()
for file in (r/'parts/files').read_text().splitlines():
 n=file[:-6]
 def files(b):
  name=(b+'-cc-corrected') if n=='circle-circle-coincident' else b+'-'+n
  return r/(name+'-noedit.solid'),r/'logs'/(name+'.gui'),r/(name+'-sketch.ui')
 def getlog(f):
  return [re.search(r'static_text "(.*?)"',row).group(1) for row in f.read_text().splitlines() if 'static_text "' in row and '#1cc' not in row]
 x,y=[files(b) for b in ('main','branch')]
 if not all(p.exists() for p in x+y):print('MISSING',file);continue
 if 'quit confirmed' not in x[1].read_text() or 'quit confirmed' not in y[1].read_text(): print('QUIT PENDING',file);continue
 if x[0].read_bytes()!=y[0].read_bytes():print('BYTES DIFFER',file)
 else:cs['same-save']+=1
 if getlog(x[1])!=getlog(y[1]):print('WINDOW DIFFER',file,getlog(x[1]),getlog(y[1]))
 else:cs['same-window']+=1
 cs['dialogs']+=2
 if any('mm3' in row for row in getlog(x[1])):cs['body-pairs']+=1
 if any('approximate:' in row for row in getlog(x[1])):cs['approximate-body-pairs']+=1
print(cs)

