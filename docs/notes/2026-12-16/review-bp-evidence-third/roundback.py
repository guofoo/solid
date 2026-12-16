from extra import *
for tree in ['main','tag']:
 for case in ['entire','collision','side-double','solidpick']:
  try:
   z=E/('old-'+tree+'-'+case)/'saved.solid'
   with win(z,'control-'+tree+'-'+case,True) as w:w.focus('Edge break','back')
  except Exception:traceback.print_exc()
