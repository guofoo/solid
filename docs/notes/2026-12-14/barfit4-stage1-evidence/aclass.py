from sweep import *
def act(w,k):
 size(w,760)
 t=ready(w)
 names=rows(t)
 marked=[s for s in names if ' (' in s or s in ['Union 1','Mirror 1']]
 clean=next(x for x in names if x in ['Box 1','Extrude 1'])
 print(k,clean,marked,flush=True)
 (w.folder/'marks.json').write_text(json.dumps(marked))
 def group(tag,photos=False):
  for wd in [760,1000,1320]:
   size(w,wd)
   record(w,tag+'-'+str(wd),photos)
 group('open')
 w.press(clean);group('clean')
 for j,row in enumerate(marked):
  w.press(row);group('select'+str(j),True)
  w.press('Fit');group('fit'+str(j))
  w.press(row);group('again'+str(j))
 w.key('Escape');group('clear')
 w.press('Sketch Front');group('editing')
if __name__=='__main__':
 for doc in sys.argv[1:]:
  with window('A-'+doc,parts/(doc+'.solid')) as w:
   act(w,doc)
