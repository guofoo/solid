from runwin8 import *
actual=42.059481736
same='42.059482'
def precision(n):
 d=twofile()
 sk=d['items'][0]['sketch']
 sk['points'][1]['at'][1]=(actual**2-400)**.5
 sk['constraints'][3]['value']=actual
 sk['constraints'][4]['value']=2.000000268
 sk['curves'][37]['radius']=1.000000134
 if n==2:
  sk['curves']=[sk['curves'][0],sk['curves'][37]]
  sk['points']=[p for p in sk['points'] if p['id'] in [1,2,39,202]]
  sk['outlines']=[q for q in sk['outlines'] if q['curves']==[38]]
 return d
def numbers(w,f,op,bye):
 start(w);w.press('Pick')
 if op.startswith('stand'):
  w.size()
  w.enter({'stand':same,'standdiff':'44','standfull':str(actual)}[op],'size',None)
 mouse(w,'dblclick',(829,489) if '-n-2-' in w.tag else (704,377),80.,wait=True)
 stable(w);a=sample(w,'open')
 if a['value'] is None or 'Distance 1' not in a['bar']:
  w.grab('missing');raise AssertionError(a)
 if f=='size':w.size()
 if op in ['type','equal','round','set','retry','undo','blank','chain','back','redo','acc','deleteall','repeat','undo2','singleset','paste']:
  if op=='retry':
   w.enter('12',f,None);w.key('ReturnKey');stable(w);sample(w,'refused')
  if op in ['set','acc','singleset']:
   target=where(w,f)
   if op=='acc':args=['replace_text','from=0','to='+str(len(sample(w,'before')[f]))]
   else:args=['set_value']
   print('ACCESS',w.tag,w.rc('ui','act',*args,'node='+target['id'],'t='+same,'json=1')[:85])
  elif op in ['type','retry','paste']:w.text(same)
  elif op=='equal':w.enter(same,f,None)
  elif op=='chain':w.enter('44',f,None)
  elif op in ['blank','undo','redo','undo2']:
   w.text('44');sample(w,'insert')
   if op=='blank':w.key('KeyA','logo=1');w.key('Backspace')
   else:
    w.key('KeyZ','logo=1')
    if op=='redo':w.key('KeyZ','logo=1','shift=1')
  elif op=='repeat':
   w.text('44');w.key('KeyA','logo=1');w.text(same)
  elif op=='deleteall':w.key('KeyA','logo=1');w.key('Backspace')
  else:
   if f=='size':w.text(same)
   w.key('ArrowRight');w.text('7');sample(w,'extra');w.key('Backspace')
 pre=sample(w,'beforeexit')
 if bye=='return':w.key('ReturnKey')
 if bye=='tab':w.key('Tab')
 if bye=='click':w.click(910,350)
 if bye=='escape':w.key('Escape')
 if bye=='cmd':w.key('KeyS','logo=1')
 if bye=='save':w.press('Save')
 stable(w);sample(w,'answer')
 if op=='chain':
  for i in range(3):
   w.key('Tab');stable(w);sample(w,'tab'+str(i))
 if bye in ['save','cmd']:snap(w,'firstwrite')
 saved(w)
if __name__=='__main__':
 for group in sys.argv[1:]:
  def play(n,f,op,b='return'):probe('n-'+str(n)+'-'+f+'-'+op+'-'+b,precision(n),numbers,f,op,b)
  if group=='pilot':
   for n in [200,2]:
    for op in ['none','stand','standdiff','type']:play(n,'value',op)
  elif group=='more':
   for n in [200,2]:
    for op in ['stand','standdiff','none']:
     for b in ['cmd','save','escape','tab','click']:play(n,'value',op,b)
    for f in ['value','size']:
     for op in ['set','acc','equal','retry','undo','blank','back','chain','repeat','redo','deleteall']:play(n,f,op,'tab' if op=='chain' else 'return')
     if f=='size':play(n,f,'type')
  elif group=='repro':
   for n in [200,2]:
    for op in ['none','stand','standdiff','type','set','back','undo','acc','equal','retry','blank','chain']:
     for f in (['value'] if op.startswith('stand') or op=='none' else ['value','size']):play(n,f,op)
