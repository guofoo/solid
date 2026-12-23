from pathlib import Path
import re,sys,collections
p=Path(__file__).parent
t=(p/(sys.argv[1]+'.out')).read_text().splitlines()
bad=[a for a in t if 'the run as built is None' in a]
labels={a.split(': the run')[0] for a in bad}
print(len(bad),len(labels))
print(collections.Counter((a.split()[0],a.split()[3],a.split()[2]) for a in labels))
print(collections.Counter((a.split()[0],a.split()[3],a.split()[2]) for a in labels if 'p1e' not in a and 'p237' not in a))
for a in t:
 if 'panicked' in a or ': removes ' in a or ': failed (' in a or ': keeps ' in a or ': shows ' in a:print(a[:165])
(p/'new_runs.txt').write_text('\n'.join(sorted(a for a in t if a.startswith('ROW ') and a[4:].split(' | ')[0] in labels))+'\n')
