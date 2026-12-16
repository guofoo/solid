from moreBT import *
def measurepair(partial):
 with window('measurebar'+str(partial),R/('closebar'+str(partial)+'0/made.solid'))as w:
  w.row('Circular Pattern 1');r.until(lambda:('48000 mm3'if partial else '72000 mm3')in str(w.nodes()),'pattern volume')
  before=w.save('before')
  w.press('Top');w.press('Fit');w.quiet();w.press('Measure');w.quiet();w.frame('measure')
  coords=list(map(int,input('clicks for '+str(partial)+'\n').split()))
  for j,(x,y)in enumerate(zip(coords[::2],coords[1::2])):
   w.click(x,y);w.quiet();w.snap('point'+str(j));print(w.status(),flush=True)
  w.frame('end')
  print('UNCHANGED',w.save('after')==before)
batch([(measurepair,(b,))for b in [True,False]])
