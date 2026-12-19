from pathlib import Path
import os,sys,shutil,subprocess as sp,json,re,traceback,contextlib
import r
R=Path(os.environ['REVIEW'])
BO=Path(os.environ['BO'])
TREE=Path.cwd()
E=Path(os.environ['ROOT'])/'docs/notes/2026-12-15/finishsay1-stage1-evidence'
BOX=TREE/'app/src/finish/reach_parts/box.solid'
TURN=BO/'w1/turned-sketches.solid'
def part(p):return p if isinstance(p,Path) else E/'parts'/(p+'.solid.unchecked')
class Window(r.W):
 def snap(self,tag,quiet=True):
  if quiet:self.quiet()
  ns=self.nodes()
  (self.folder/(tag+'.json')).write_text(json.dumps(ns,ensure_ascii=False))
  d={n['path'].split('.')[-1]:n.get('value') or n.get('text') or '' for n in ns if n['role']=='text_field'}
  rows=[n['name'] for n in ns if n['role']=='button' and 'object_list' in n['path']]
  texts=[n['text'] for n in ns if n['role']=='static_text' and (('property_scroll' in n['path']) or n['path'].endswith('status_line.status') or n['path'].endswith('sketch_status')) and n.get('text')]
  print(self.folder.name,tag,d,rows,' | '.join(texts),flush=True)
  return d
 def row(self,name):self.row_click(name,True);self.quiet()
 def save(self,tag):
  self.press('Save')
  r.until(lambda:re.search('Saved |Cannot save|already saved',self.status(),re.I),'save for '+tag)
  b=self.doc.read_bytes()
  (self.folder/(tag+'.solid')).write_bytes(b)
  print('SAVE',tag,self.status(),flush=True)
  return b
 def edit(self,key,x,tag,save=True):
  self.type_field(key,x)
  d=self.snap(tag)
  if save:self.save(tag)
  return d
 def front(self):self.press('Front');self.press('Fit');self.quiet()
 def frame(self,tag):self.rc('grab','out='+str(self.folder/(tag+'.png')))
@contextlib.contextmanager
def window(name,src,width=1320,main=False):
 folder=R/('main-'+name if main else name)
 (folder/'data').mkdir(parents=True)
 (folder/'locks').mkdir()
 doc=folder/'case.solid'
 shutil.copyfile(part(src),doc)
 env=dict(os.environ,MAKEPAD_HIDE_WINDOWS='1',SOLID_DATA_DIR=str(folder/'data'),SOLID_LOCK_DIR=str(folder/'locks'))
 with (folder/'app.log').open('w') as f:
  p=sp.Popen([str((R/'main/target/release' if main else r.BIN)/'solid'),'--remote',str(doc)],env=env,cwd=folder,stdout=f,stderr=sp.STDOUT)
 w=Window(p.pid);w.folder=folder;w.doc=doc
 try:
  r.until(lambda:p.poll()!=None or f'pid={p.pid} ' in (folder/'app.log').read_text(),'remote pid')
  r.until(lambda:'3D view' in str(w.nodes()),'view')
  w.resize(width);w.quiet()
  yield w
 finally:
  if p.poll()==None:w.rc('quit')
  p.wait(timeout=r.HANG)
  gone=str(p.pid) not in sp.run(['/usr/bin/pgrep','-x','solid'],text=True,capture_output=True).stdout.split()
  with (R/'closed.tsv').open('a') as f:print(folder.name,p.pid,'quit',p.returncode,gone,file=f)
  assert gone and p.returncode==0
def batch(cases):
 bad=[]
 for fn,args in cases:
  try:fn(*args)
  except Exception:traceback.print_exc();bad.append((fn.__name__,args))
 print('cases',len(cases),'errors',bad,flush=True)
 if bad:sys.exit(1)
def place(tag,src,rows):
 with window(tag,src) as w:
  for row in rows:
   w.row(row);w.snap(row)
   it=next(i for i in json.loads(w.doc.read_bytes())['items'] if i['name']==row)
   print(row,'file',it['position'],it['rotation'])
def live(add):
 with window('auto' if add else 'built',BOX) as w:
  w.row('Box 1')
  if add:w.edit('pos_x','12.3456789','x',False)
  w.edit('rot_x','37','rx',False);w.edit('rot_z','30','rz',False)
  if add:w.press('Cylinder')
  else:
   w.press('Fit');w.quiet();w.click(630,420);w.press('Sketch on Face');w.quiet();w.press('Rectangle');w.click(600,400);w.click(700,480);w.press('Finish Sketch');w.quiet();w.row('Sketch 1')
  w.snap('made');w.frame('made')
  print('file',[(i['name'],i['position'],i['rotation']) for i in json.loads(w.save('made'))['items']])
def typed():
 with window('typed',BOX) as w:
  w.row('Box 1')
  for j,(key,x) in enumerate([('param0','0.3in'),('param1','0.1+0.2'),('param2','0.7 in'),('param0','1in/3'),('rot_x','1rad'),('pos_x','12.3456789'),('pos_x','0.000001'),('pos_x','0.0000009')]):
   w.edit(key,x,str(j));print('file',json.loads(w.doc.read_bytes())['items'][0])
def follow(roll,tool,width=1320,main=False):
 with window(('roll' if roll else 'show')+str(tool)+str(width),'a-done' if roll else 'hidden',width,main) as w:
  if roll:w.row('Fillet 1');w.press('Roll Back');w.quiet();w.key('Escape');w.quiet()
  if tool:w.press('Sketch on Face')
  w.row('Fillet 1' if roll else 'Box 1')
  if not tool:w.press('Sketch on Face')
  w.snap('before')
  if roll:w.press('Roll Forward')
  else:w.toggle_part('Part 1')
  w.snap('step');w.press('Sketch on Face');w.snap('again')
  if roll:w.press('Top');w.quiet();w.click(600,360)
  else:w.front();w.click(650,425)
  w.snap('end')
  assert any(n.get('name')=='Finish Sketch' for n in w.buttons())
if __name__=='__main__':
 batch([(place,('bracket',TREE/'samples/bracket.solid',['Sketch 2'])),(place,('knob',TREE/'crates/model/tests/digits/knob.solid',['D sketch'])),(live,(False,)),(place,('turned',TURN,['Sketch 1','Sketch 2'])),(live,(True,)),(typed,())]+[(follow,(roll,t)) for roll in (False,True) for t in (True,False)])
