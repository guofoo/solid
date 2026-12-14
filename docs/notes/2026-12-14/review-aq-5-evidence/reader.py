exec((__import__('pathlib').Path(__file__).parent/'arcs-ui.py').read_text().rsplit('for op in sys.argv',1)[0])
u=Path(os.environ['U'])
def built(v):
 v.press('Extrude');t=status(v,'extrude')
 if 'button "Extrude 1"' in t:
  v.press('Extrude 1')
  v.wait(lambda t:'failed' in t or ('mm3' in t and 'checking exact geometry' not in t and 'building' not in t.lower() and ('about ' not in t or 'approximate:' in t)), 'end of extrusion')
  status(v,'final');v.frame('final')
  v.press('Save');status(v,'written')
def inspect(plat,label,file):
 with ArcWindow(plat,label,file) as v:
  t=status(v,'before')
  if 'button "Sketch 1"' not in t:return
  v.press('Save');v.wait(lambda t:'Saved ' in t,'saved original'); status(v,'untouched')
  print('SAME',v.dir.name, file.read_bytes()==v.path.read_bytes(),flush=True)
  shutil.copyfile(v.path,v.dir/'untouched.solid')
  v.press('Sketch 1');status(v,'summary')
  v.edit();v.press('Finish Sketch');status(v,'finish')
  built(v)
if __name__=='__main__':
 for i in range(4):
  src0=(u/f'windows/old-flat{i}/flat{i}.solid' if i!=3 else w/'crates/model/tests/fixtures/read-as-tag/lobes-with-a-spike-5e-10.solid')
  for p in ['new','old']:inspect(p,'r'+str(i),src0)
