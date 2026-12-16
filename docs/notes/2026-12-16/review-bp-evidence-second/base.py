from pathlib import Path
import os
r=Path(os.environ['REVIEW']);p=r.parent
for a,b in [('probe','probe'),('window','window'),('exact','replay'),('extra','extra'),('ready','ready'),('tally','tally')]:
 s=(p/(a+'.py')).read_text().replace("old=E.parent/","old=E.parent.parent/").replace("checking exact geometry|","checking exact geometry|\\(checking\\)|")
 s=s.replace("s.stable();s.press(b);s.stable();s.show(m)","s.stable();s.press(b);s.stable();s.read()\n  if any('Checking the input' in v for v in s.txt):s.press(b);s.stable()\n  s.show(m)")
 (r/(b+'.py')).write_text(s)
