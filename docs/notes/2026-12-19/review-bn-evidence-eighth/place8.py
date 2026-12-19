from number8 import *
def made(n):
 d=precision(n)
 sk=d['items'][0]['sketch']
 del sk['constraints'][3]
 sk['points'][1]['at'][1]=37.0000003125
 return d
def play(w,n,how,typed):
 start(w);w.press('Pick')
 a,b=((916,404),(850,400)) if n==2 else ((757,323),(811,340))
 if how=='pick':w.click(*a)
 else:w.press('Dimension')
 if typed in ('equal','changed'):
  w.size();w.enter('17' if typed=='equal' else '19','size',None)
 if how=='pick':w.press('Dimension')
 else:w.click(*a);w.click(*b)
 stable(w);s=sample(w,'open')
 w.grab('open')
 if 'Length' in s['bar'] and 'Type its value' in s['bar'] or 'Size has' in s['bar']:
  if typed=='over':w.enter('17','value',None)
  sample(w,'checked')
  w.key('ReturnKey')
  stable(w);sample(w,'answer')
 saved(w)
if __name__=='__main__':
 for n in [2,200]:
  for how in ['pick','tool']:
   for t in ['equal','none','changed','over']:probe(f'made-{n}-{how}-{t}',made(n),play,n,how,t)
