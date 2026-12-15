from event import *
for wd in [1000,760,1320]:
 with window('event'+str(wd),parts/'event.solid') as w:
  size(w,1000);ready(w)
  w.press('Sketch 2');w.press('Edit Sketch');done(w)
  w.click(538,450);t=record(w,'selected',True)
  size(w,wd)
  record(w,'resized')
  fields=re.findall('text_field(?: ="([^"]*)")? focusable',t)
  print(fields,flush=True)
  if '10' not in fields:continue
  field(w,fields.index('10'),'14',False)
  record(w,'typed')
  w.rc('click','x=524','y=60','wait=1')
  record(w,'finish')
  t=record(w,'after',True,done(w))
  w.press('Edit Sketch');w.press('Finish Sketch');record(w,'repeat',True)
