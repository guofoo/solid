from read7 import *
def run(t,label,bottom=False):
 src=six/('below-stock' if bottom else 'made-stock')/'ready.solid'
 with win(src,label+'-'+t,t=='main') as w:
  view='Bottom' if bottom else 'Top'
  w.view(view,math.sqrt(12500))
  w.hit(20,0,'hover');w.stable();w.show('pick');textrow(w,'pick')
  if not any('edge' in n.lower() for n in w.txt if 'Picked' in n):print('VERIFY',w.txt)
  w.press('Chamfer');w.stable();w.show('created')
  if not any(n.startswith('Chamfer 1') for n in w.names):return
  check(w,'Chamfer 1','initial')
  w.press('Mirror 1','Remove Feature')
  check(w,'Chamfer 1','removed',True)
  w.view(view,math.sqrt(2900));w.focus('Chamfer 1','ready');w.press('Edges');w.stable();w.show('edges')
  w.hit(-20,0,'add');w.stable();w.show('added');textrow(w,'added')
  if '2 edges' not in w.all:return
  w.press('Finish');w.wait('edge edit finished',lambda:'Take Away Lost' not in w.names and 'Finish' not in w.names)
  check(w,'Chamfer 1','saved')
for t in sys.argv[1:]:
 for n in ['top','bottom']:safely(run,t,'cap-'+n,n=='bottom')
