from pathlib import Path
import sys,re
r=Path(__file__).resolve().parents[1]
def selections():
 out={}
 for file in ['clamp-built','clamp','bracket','sheave-built']:
  entries={'clamp-built':[(5,'the bore'),(10,'the slit'),(11,'the cross hole'),(12,'the chamfer on the slit rims')],'clamp':[(5,'the bore'),(10,'the slit'),(11,'the cross hole'),(12,'the chamfer on the slit rims')],'bracket':[(7,'the L and gussets'),(14,'the chamfer'),(9,'the holes'),(12,'the slot'),(13,'the fillet')],'sheave-built':[(2,'the Revolve'),(5,'the groove'),(10,'the keyway'),(12,'the lightening holes'),(13,'the first set screw (Up to Next into the bore)'),(14,'the second set screw')]}[file]
  for id,n in entries:
   name='E/'+file+'.solid: '+n+(' (hand, 4 decimals)' if file=='sheave-built' and id!=2 else '')
   out[name]=('engineer',file+'-'+str(id))
 for l in (r/'table.log').read_text().splitlines():
  if l.startswith('ROW N3:') and not 'a million out' in l:
   n=l[4:].split(' | ')[0];m=re.search(r'plate ([\d.]+)x.* patterned ([^ ]+) apart',n)
   out['E/'+n]=('engineer','N3-'+m[1]+'-'+str(float(m[2])))
 return out
