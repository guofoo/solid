from grid import *
def coords(s):return {p['id']:p['at'] for p in s['points']}
def showpoints(s):return [[round(z,6) for z in pair] for pair in coords(s).values()]
def trydim(key,hold,mode=''):
 f=fixture(key,hold)
 name='dim'+mode+'-'+key+'-'+hold
 with window(name,f.doc):
  base=save('base')
  if key=='K' or mode=='axis':
   x,y=(f.x,f.y)
   if mode=='axis' and key in ['RU','RV']:
    x,y=(0,0) if hold=='center' else (f.x+f.w,f.y+f.h)
   click(*project(f,x,y))
   ui=snapshot('point')
   assert 'Point ' in ui and len(fields(ui))==3, (status(),fields(ui))
   ax=(-7,0) if f.vertical else (0,-6) if f.x==0 or hold=='along' else (0,f.y+14)
   if hold=='rim':ax=(14,0) if f.vertical else (0,14)
   click(*project(f,*ax),shift=True)
   ui=snapshot('axis')
   print(name,'picks',status(),flush=True)
   target=str(f.x+8) if key=='K' else f.want
  else:
   ui=select(f)
   target=str(f.h+20 if f.vertical else f.w+20) if key in ('RU','RV') else f.want
  press('Dimension')
  ui=snapshot('added')
  result=dict(key=key,hold=hold,target=target,added=read(ui))
  if 'Dimension added' in result['added']['bar'] and 'static_text "Value"' in ui:
   typefield(ui,1,target)
   ui=snapshot('set')
   result['set']=read(ui)
   setpose=save('set')
   result['pose']=showpoints(setpose)
   assert len(setpose['constraints'])>len(base['constraints'])
   assert 'static_text "Value"' in remote('ui')
   keypress('Delete')
   ui=snapshot('deleted')
   result['deleted']=read(ui)
   restored=save('deleted')
   result['restored']=showpoints(restored)
   result['maxchange']=max(math.dist(pair,coords(restored)[p]) for p,pair in coords(setpose).items() if p in coords(base))
  else:save('refusal')
  print(name,target,result.get('set',result['added'])['bar'],result.get('pose',''),result.get('maxchange',''),flush=True)
  (parts/name/'trial.json').write_text(json.dumps(result,indent=2))
if __name__=='__main__':
 for name in sys.argv[1:]:
  try:trydim(*name.split('-'))
  except Exception: print('FAIL',name,traceback.format_exc(),flush=True)
