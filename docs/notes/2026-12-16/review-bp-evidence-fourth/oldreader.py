from extra import *
def cross(src,tree):
 label='old-'+tree+'-'+src.parent.name
 control=True if tree=='main' else 'tag'
 with win(src,label,control) as w:
  assert 'Could not open' not in w.all
  w.focus('Chamfer 1','before')
  getfield(w,'name','Edge break')
  w.focus('Edge break','changed');z=w.write('saved')
  print('OLD',label,'dropped',b'removed_repeats' not in z.read_bytes(),data(z)['items'][-1].get('pick_names'))
 with win(z,label+'-back') as w:
  w.focus('Edge break','back');q=w.write('again')
  print('BACK',label,'equal',q.read_bytes()==z.read_bytes())
for tree in sys.argv[1:]:
 for case in ['legacy','rename','collision','entire','side-double','side-rev','solidpick']:
  try:cross(E/case/'saved.solid',tree)
  except Exception:traceback.print_exc()
