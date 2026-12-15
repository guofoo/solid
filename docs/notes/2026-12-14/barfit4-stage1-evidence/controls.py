from routes import *
for doc in ['drill','Loft','Sweep']:
 with window('control-'+doc,parts/(doc+'.solid')) as w:
  size(w,1320);ready(w);edit(w);w.press('Finish Sketch')
  record(w,'finish',True,done(w))
