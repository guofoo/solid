from extra import *
def windows(case,control):
 lab=('parent-' if control else '')+case+'-ready'
 row='Linear Pattern 1'
 d=data(old/'close2/part.solid')
 pattern=d['items'][-1]
 hole=d['items'][-2]
 if case=='circle':
  pattern['name']=row='Circular Pattern 1'
  pattern['pattern']=dict(source=3,whole_body=False,type='circular',axis='y',center=[-20.,0.,-5.],count=6,angle=360.)
 if case=='miss':
  pattern['pattern']=dict(source=3,whole_body=False,type='linear',axis='x',spacing=20.,count=3)
 if case=='before':
  pattern['pattern']=dict(source=3,whole_body=False,type='linear',axis='x',spacing=20.,count=3)
  hole['hole']['at']['point'][0]=-40.
 if case=='long':
  d=data(old/'pair/part.solid')
 if case=='nested':
  d=data(Path('docs/notes/2026-12-04/review-n-work/multi-ui.solid'))
  row='Mirror 1'
 if case=='reverse':
  d=data(old/'mirror.solid')
  pattern['pattern']=dict(source=5,whole_body=False,type='linear',axis='z',spacing=12.,count=3)
  pattern['id']=6;d['next_id']=7;d['items'].append(pattern)
 if case=='solidbody':
  d=data(old.parent/'fifth/tagFinish/made.solid')
  d['items'].pop()
 if case in ('edge','cyl'):
  d=data(E/(case+'-model.solid'))
 if case.startswith('orig'):
  d=data(old/('linear.solid' if 'row' in case else 'mirror.solid'))
  row=d['items'][-1]['name']
 if case=='fresh':
  d=data(old/'linear.solid'); d['items'].pop(); d['next_id']=4
 src=make(lab+'-input',d)
 with win(src,lab,control) as w:
  if case=='miss':
   w.focus('Box 1','box');getfield(w,'param0','30');w.show('narrow')
  if case=='nested':
   w.focus('Linear Pattern 1','seed');w.press('Mirror');w.stable();w.show('plane');print(w.names)
   w.press('Right plane');w.wait('Mirror 1 in the tree',lambda:any(x.startswith('Mirror 1') for x in w.names));w.stable()
  if case=='fresh':
   w.focus('Hole 1','seed');w.press('Linear Pattern');w.stable();w.show('created')
  w.focus(row,'panel');w.show('frame',grab=True)
  if case=='long':
   row='copy 99 of Mirror 77 on the left and right side of the mounting plate'
   getfield(w,'name','copy 99 of Mirror 77 on the left and right side of the mounting plate')
   w.stable();w.show('after',grab=True)
  if case=='solidbody':
   w.view('Front',math.sqrt(40**2+34**2+20**2));w.hit(15,12);w.show('picked')
  if case.startswith('orig'):
   finish='Fillet' if 'fillet' in case else 'Chamfer'
   w.view('Top',math.sqrt(5600));w.hit(-12,0);w.show('pick');assert 'Selected edge' in w.all
   w.press(finish);w.stable();w.focus(finish+' 1','made')
   getfield(w,'param0','0.5');w.focus(finish+' 1','standing');w.write('before')
   w.press(row,'Remove Feature');w.stable();w.focus(finish+' 1','gone');row=finish+' 1'
  z=w.write('saved')
 if case in ('fresh','nested','reverse','long') or case.startswith('orig'):checkback(z,lab,row,control)
if __name__=='__main__':
 for case in sys.argv[1:]:
  try:windows(case.removeprefix('parent-'),case.startswith('parent-'))
  except Exception:traceback.print_exc()
