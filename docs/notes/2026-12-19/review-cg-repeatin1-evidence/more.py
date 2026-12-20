import window as driver
from window import *
R=D/('results-'+rev)
def verify(name,row,expected,tool=None):
 path=D/(name+'.solid.unchecked')
 shutil.copyfile(R/path.name,path)
 with window(name,path):
  snap('tree')
  if tool:
   press('Union 1')
   press(tool)
   if tool=='Circular Pattern':press('Z axis')
   elif tool=='Mirror':press('Top plane')
   wait('button "'+tool+' 1"')
   snap('insert')
  press(row)
  v=settled()
  snap('final')
  print(name,'volume',v,'expected',expected,flush=True)
  rc('grab','out='+str(driver.folder/'result.png'))
  if tool:save(path)
cases=[
 ('before-Chamfer','Chamfer 1',104607.,'Circular Pattern'),
 ('before-HoleFace','Hole 1',101536.-9*math.pi,'Mirror'),
 ('before-SketchFaceExtrude','Union 2',102304.+6.75*math.pi,'Linear Pattern'),
 ('before-UpToFace','Cut 1',102304.-40.5*math.pi,'Linear Pattern'),
 ('before-Shell','Shell 1',102304.-98*98*8-60*25,'Linear Pattern'),
 ('before-Plane','Extrude 3',12*math.pi,'Linear Pattern'),
 ('WholeMirror-left-Chamfer','Chamfer 1',201535.,None),
 ('Whole-plate-HoleFace','Hole 1',201536.-9*math.pi,None)]
for idx in sys.argv[2:]:verify(*cases[int(idx)])
