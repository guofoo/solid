from roads import *
def support(lab,src,before=False,tree=False):
 with win(src,lab,tree) as w:
  if before:
   w.focus('Box 1','stock');w.press('Mirror');w.stable();w.show('mirror');print(w.names)
   return
  w.press('Select','Top','Fit');w.read();x,y,b,h=next(n['bounds'] for n in w.n if n['role']=='canvas')
  w.xy(x+b*.5,y+h*.5);w.stable();w.show('top')
  w.press('Sketch on Face');w.stable();w.show('drawing');print('DRAWING',w.names,[t for t in w.txt if 'Sketch on' in t])
  if not any(n.startswith('Sketch 1') for n in w.names):return
  w.press('Circle');w.read();x,y,b,h=next(n['bounds'] for n in w.n if n['role']=='canvas')
  for a in [0,25]:w.xy(x+b*.5+a,y+h*.5)
  w.key('Escape');w.stable();w.show('drew')
  if 'Finish Sketch' in w.names:w.press('Finish Sketch')
  elif 'Finish' in w.names:w.press('Finish')
  w.stable();w.show('finished');print(w.names)
  w.focus('Sketch 1','support');w.write('before')
  w.press('Mirror 1','Remove Feature');w.focus('Sketch 1','lost')
  print('SUPPORT',w.label,[t for t in w.txt if 'Sketch on' in t]);w.write('removed')
  change(w,'Box 1','Base');w.focus('Sketch 1','renamed');print('HEADING',w.label,[t for t in w.txt if 'Sketch on' in t]);z=w.write('saved')
 checkback(z,lab,'Sketch 1',tree)
if __name__=='__main__':
 d=data(base/'drawings/rim-before.solid');d['items']=d['items'][:1];d['next_id']=2
 src=make('box',d)
 if 'start' in sys.argv:support('realbox',src,True)
 if 'xz' in sys.argv:
  i=copy.deepcopy(d['items'][0]);del i['shape'];i.update(id=2,name='Mirror 1',mirror={'source':1,'whole_body':True,'plane':'xz','offset':10.,'keep':True})
  d['next_id']=3;d['items'].append(i)
  support('reflect',make('mirrorbox',d))
