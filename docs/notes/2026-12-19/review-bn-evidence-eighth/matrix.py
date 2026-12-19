from review import *
def stock(face,kind):
 if face=='plain' and kind not in ['edge','rim','ref','refangle','refround','refaxis']:return
 shape=dict(type='cylinder',radius=30,height=10) if kind in ['rim','refround'] else dict(type='box',width=120,height=10,depth=80)
 return dict(format='solid-document',version=10,units='mm',next_id=2,items=[dict(id=1,name='Plate',position=[0,0 if face=='face' else -5,0],rotation=[0,0,0],color=[207,73,109],visible=True,shape=shape)])
def prepare(w,face,kind):
 doc=stock(face,kind)
 if doc:
  until(w.tree,lambda s:'"name":"Plate"' in s,'Plate row')
  w.press('Plate');w.press('Top')
  until(w.tree,lambda t:'checking exact geometry' not in t and 'volume ' in t,'final body on Plate')
  until(lambda:w.rc('settled'),lambda s:'"settled":true' in s,'stock settled')
  diag=math.sqrt(7300 if kind in ['rim','refround'] else 20900)
  distance=.54*diag/math.sin(math.radians(16))
  w.projection=(650,450,329/math.tan(math.radians(16))/(distance-5))
  if face=='face':
   w.at(7,8)
   assert 'Selected: 1 face' in w.tree(),w.bar()
   w.press('Sketch on Face')
  else:w.press('Sketch Top')
  until(lambda:w.rc('settled'),lambda s:'"settled":true' in s,'editor settled')
 else:w.press('Sketch Top')
def draw(w,kind):
 def path(tool,*ps):
  w.press(tool)
  for p in ps:w.at(*p)
  if tool in ('Arc','Line','Centreline'):w.key('Escape')
 if kind in ['line','gap','angle']:path('Line',(20,10),(30,10))
 if kind in ['gap','pointline']:path('Line',(10,30),(35,30))
 if kind in ['points','pointline','axis','near','across','edge']:path('Point',(15,10))
 if kind=='points':w.at(15,30)
 if kind in ['across','near']:path('Centreline',(30,-20),(30,30))
 if kind=='angle':path('Line',(-40,10),(-20,25))
 if kind=='circle':path('Circle',(-30,-20),(-20,-20))
 if kind=='arc':path('Arc',(10,-25),(30,-25),(20,-15))
 if kind=='rim':path('Point',(10,0))
 w.press('Pick');w.key('Escape')
# Geometry and label locations at placement, in screen-oriented mm.
spec={
 'line': ([(25,10)],(25,8.8),'length',10),
 'points': ([(15,10),(15,30)],(15,20),'distance',20),
 'pointline': ([(15,10),(25,30)],(15,20),'distance_to_line',20),
 'gap': ([(25,10),(25,30)],(20,20),'distance_to_line',20),
 'near': ([(15,10),(30,5)],(22.5,10),'distance_to_line',15),
 'across': ([(15,10),(30,5)],(48.6,10),'diameter_to_line',30),
 'arc': ([(20,-15)],(20,-11),'radius',10),
 'angle': ([(25,10),(-30,17.5)],(-2.5,13.75),'angle',36.87),
 'circle': ([(-30,-10)],(-21.23,-11.23),'diameter',20),
 'axis': ([(15,10),(30,0)],(15,5),'distance_to_line',10),
 'edge': ([(15,10),(25,40)],(15,25),'distance_to_line',30),
 'rim': ([(10,0),(30,0)],(5,0),'distance_to_round',10),
 'ref': ([(25,40)],(0,34),'length',120),
 'refangle': ([(25,40),(60,10)],(56,36),'angle',90),
 'refround': ([(30,0)],(26.3,26.3),'diameter',60),
 'refaxis': ([(60,40),(25,0)],(60,20),'distance_to_line',40),
}
def place(w,k,r,fast=False):
 pts,lab,_,_=spec[k]
 if r=='T':w.press('Dimension')
 for i,p in enumerate(pts):w.at(*p,shift=(r=='P' and i>0),fast=fast and r=='T' and i==len(pts)-1 and k not in ['line','near','across','axis','ref'])
 if r=='P':w.press('Dimension',fast=fast)
 elif k in ['line','ref']:w.at(25,-7 if k=='line' else 50,fast=fast)
 elif k in ['near','across','axis','refaxis']:
  w.state('prompt')
  if 'Click to place' in w.bar():w.at(42 if k=='across' else 20,17,fast=fast)
def double(w,k):
 w.press('Pick');w.key('Escape');w.at(*spec[k][1],dbl=True)
def sample(w,f,k,r):
 prepare(w,f,k);draw(w,k);place(w,k,r);s=w.state('placed');w.grab('placed')
 if k.startswith('ref') and not s['value']:
  w.text('5');w.state('digit');w.key('ReturnKey');w.state('referenceReturn');w.save();return
 if not s['value']:w.save();return
 w.key('Escape');w.state('kept');w.key('Escape');w.state('down')
 w.save('initial')
 double(w,k);s=w.state('double')
 if s['focus']=='Value':
  w.enter('40' if k=='across' else '12');w.grab('answered');w.save()
 else:w.grab('miss')
if __name__=='__main__':
 for f in os.environ.get('FACES','plain face').split():
  for k in sys.argv[1:] or spec:
   for r in os.environ.get('ROUTES','T P').split():
    if k=='across' and r=='P':continue
    try:
     with session(os.environ.get('PREFIX','sample')+'-'+f+'-'+k+'-'+r,stock(f,k)) as w:sample(w,f,k,r)
    except Exception:traceback.print_exc()
