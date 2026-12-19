from sweep import *
from labels import order
for mode in 'fast size tab click save reject plain escape'.split():
 for f,k,r in order():
  tag='-'.join(('grid',mode,f,k,r));d=D/'windows'/tag
  if (d/'saved.json').exists() and 'Saved' in json.loads((d/'states').read_text().splitlines()[-1])['bar']:continue
  try:
   with session('redo-'+tag,stock(f,k)) as w:one(w,f,k,r,mode)
  except Exception:traceback.print_exc()
