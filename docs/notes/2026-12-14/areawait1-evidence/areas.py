from window import *
for nm in ['bothsplit','bothlong','mixed','PlaneSketch-SplitWhole','goneendsplit']:
 for tag in (False,True):
  key=('tag-' if tag else 'trial-')+'area-'+nm
  execute(key,nm,'v:Extrude_3 row:Sketch_3 pic row:Extrude_3 row:Sketch_3 pic Edit_Sketch ready pic Finish_Sketch row:Sketch_3 v:Extrude_3',tag)
  print(key,[(f.stem,re.findall('closed outline, area ([0-9.]+)',f.read_text())) for f in sorted((r/'windows'/key/'first').glob('*.txt')) if 'closed outline, area' in f.read_text()],flush=True)
print(date())
