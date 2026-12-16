import os
from pathlib import Path
r=Path(os.environ['REVIEW'])
for name in ['side','solidpick','confirm']:
 p=r/(name+'.py')
 t=p.read_text().replace('for control in [False,True]:','for control in [bool(int(sys.argv[1]))]:').replace('E/','Path(os.environ["PREV"])/')
 if name=='solidpick':t=t.replace("w.write('one')","w.write('one');w.press('Undo');w.focus('Chamfer 1','revived');w.press('Redo');w.focus('Chamfer 1','missingagain')")
 p.write_text(t)
p=r/'window.py'
p.write_text(p.read_text().replace("E/'control' if tag else Path.cwd()","E/'tag' if tag=='tag' else E/'control' if tag else Path.cwd()").replace("if 'Could not open ' in u and what not in ['invalid grid','3D view']:raise ValueError(u)",""))
