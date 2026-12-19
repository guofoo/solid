from side import *
import window
def recovery(control):
 lab=('parent-' if control else '')+'restore'
 def copyreport(source,path):
  shutil.copyfile(source,path)
  os.utime(path,(path.stat().st_mtime-30,)*2)
  root=path.parent/'data/recovery/example';root.mkdir(parents=True)
  (root/'owner').touch();name=os.fsencode(path)
  (root/'original').write_bytes(bytes([1])+len(name).to_bytes(4,'little')+name)
  shutil.copyfile(E/'rename/saved.solid',root/'document.solid')
 try:
  window.shutil=type('Writer',(),dict(copyfile=staticmethod(copyreport)))
  with win(E/'rename/before.solid',lab,control) as w:
   w.wait('offer',lambda:any('Recover' in i for i in w.names))
   w.show('offer');print('offer',[n for n in w.names if 'ecov' in n])
   w.press(next(n for n in w.names if 'Recover' in n));w.wait('adopted',lambda:any('Chamfer 1 (failed)' in i for i in w.names))
   w.focus('Chamfer 1','recovered')
 finally:window.shutil=shutil
for control in [False,True]:
 for op in ['keep','recovery']:
  try:
   if op=='keep':
    code=(E/'side.py').read_text().split("if __name__")[0].replace("+'side-'","+'fix-'").replace('Keep the original feature','Keep Original')
    exec(code);side('keep',control)
   else:recovery(control)
  except Exception:traceback.print_exc()
