exec((__import__('pathlib').Path(__file__).parent/'check-body.py').read_text().split('for op in sys.argv')[0])
class ArcWindow(Window):
 def pos(self,u,v,click=True):
  x,y,w,h=map(int,re.search(r'(\d+),(\d+) (\d+)x(\d+)',self.rc('ui','find','role=canvas')).groups())
  s=min(w,h)/200
  xy=[f'x={x+w/2+u*s:.10f}',f'y={y+h/2-v*s:.10f}']
  self.rc('mouse','k=move',*xy,'wait=1')
  if click:self.rc('mouse','k=click',*xy,'wait=1')
 def show(self,name):status(self,name);self.frame(name)
 def finish(self):
  self.rc('key','c=Escape','wait=1');status(self,'end')
  self.press('Finish Sketch');status(self,'done')
  self.press('Save');status(self,'save')
  data=json.loads(self.path.read_text())['items'][0]['sketch']
  print(self.dir.name,'SAVED',json.dumps(data),flush=True)
def chain():
 with ArcWindow('new','arc-chain',r.parent/'blank.solid') as v:
  v.edit();v.press('Line');v.pos(0,0);v.pos(30,0);status(v,'line')
  v.press('Arc');v.show('cue')
  v.pos(50,0,False);status(v,'hover-refusal');v.pos(50,0);v.show('refusal')
  v.pos(30,20,False);status(v,'hover');v.pos(30,20);v.show('receipt')
  v.pos(0,20);v.show('continues');v.finish()
def single():
 with ArcWindow('new','arc-three',r.parent/'blank.solid') as v:
  v.edit();v.press('Arc');v.show('start')
  for i,p in enumerate([(-20,0),(0,20),(20,0)]):v.pos(*p);status(v,'click'+str(i))
  v.frame('three');v.finish()
def link(typed):
 with ArcWindow('new','arc-link-'+str(typed),r.parent/'blank.solid') as v:
  v.edit();v.press('Line');v.pos(0,0)
  for i,p in enumerate([((60,0),(60,30)),((0,30),(0,0))]):
   v.pos(*p[0],click=not typed)
   if typed:v.field(0,'60')
   status(v,'leg'+str(i));v.press('Arc');status(v,'arc'+str(i));v.pos(*p[1]);status(v,'cap'+str(i))
  v.frame('link');v.press('Finish Sketch');status(v,'done');v.press('Extrude');status(v,'extrude');v.press('Extrude 1')
  v.wait(lambda t:'volume ' in t and 'mm3' in t or 'failed' in t,'link volume or failed build')
  v.show('volume');v.press('Save');status(v,'save')
for op in sys.argv[1:]:
 if op=='single':single()
 elif op=='chain':chain()
 else:link(op=='typed')
