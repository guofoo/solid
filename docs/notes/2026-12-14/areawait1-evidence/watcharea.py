from window import *
def measure(w):
 w.row("Extrude 3")
 sel=wait(w.ui,lambda u:settled(u) and 'volume ' in u,'volume on Extrude 3')
 w.snap("solid")
 print(date(),flush=True)
 w.row("Sketch 3")
 def readings(tag):
  values=[]
  for n in range(32):
   u=w.ui()
   v=re.findall('closed outline, area (.*?) mm2',u)
   values.append(v)
   if n==0 or v!=values[n-1] or n==31:
    print('OBS',date(),tag,n,v,flush=True)
    w.snap(tag+str(n),True)
  return values
 start=readings('first')
 w.row("Extrude 3"); w.snap("again"); w.row("Sketch 3");w.snap('returned',True)
 print(date(),flush=True)
for k in range(3):
 for part in ('bothlong','bothsplit','mixed'):
  for tag in (False,True):
   ui.b=Path(os.environ['V']) if tag else b
   key='watch'+str(k)+('-tag-' if tag else '-trial-')+part
   exercise(key,p/(part+'.solid'),case,measure)
   print(key,[a.split(' PST ')[-1] for a in (r/'checks'/(key+'.txt')).read_text().splitlines() if a.startswith('OBS ')],flush=True)
print(date())
