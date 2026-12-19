from more4 import *
import keys4
def presskey(w,c,pad=False,fast=False):
 key={' ':'Space','(':'Key9',')':'Key0','-':'Minus','+':'Equals','.':'Period',',':'Comma','/':'Slash'}.get(c,'Key'+c.upper())
 if pad:key={'-':'NumpadSubtract','.':'NumpadDecimal'}.get(c,'Numpad'+c)
 flags=['shift=1'] if c in '()+A' else []
 if c.isalnum() and not pad or c==' ':results=[w.key(key,*flags)]
 else:results=[w.rc('key','k=down','c='+key,'no_text=1',*flags),w.text(c),w.rc('key','k=up','c='+key,'wait=1',*flags)]
 for r in results:
  if '"ok":1' not in r:print('REJECTED',key,r)
 return True
keys4.typedkey=presskey
def diam(w):
 w.press('Sketch Top');sw.draw(w,'circle');sw.place(w,'circle','P')
 w.grab('spot');w.state('placed')
 w.at(-22.8,-12.8);a=w.state('canvas')
 if not a['value']:w.grab('miss')
 presskey(w,'-');w.state('sign');presskey(w,'3');w.state('digit');apply_exit(w,'ReturnKey')
def runminus(w,wk,by):
 label(w,wk)
 presskey(w,'-');w.state('sign');presskey(w,'3');w.state('digit')
 if by=='cmd':savekey(w);w.save()
 else:apply_exit(w,by)
if __name__=='__main__':
 for group in sys.argv[1:]:
  if group=='minus':
   for wk in [False,True]:
    for by in ['ReturnKey','Tab','click','Save','cmd']:probe('minus'+str(wk)+by,big() if wk else None,runminus,wk,by)
  if group=='tool':
   for wk in [False,True]:
    for pre in ['blank','typed','same','focused']:
     for act in ['Q','Pick','Qesc','W','Move','E','Rotate','A','ShiftA','F','Fit']:
      probe('tool-'+str(wk)+pre+act,big() if wk else None,toolbar,wk,act,pre)
  if group=='other':
   probe('diameter',None,diam)
   probe('angle',None,curves,'angle')
   for c in ['-','3','.','enter']:probe('ref'+c,sw.stock('face','ref'),ref,c)
   probe('arc',None,arc)
   for wk in [False,True]:
    for t in ['-3','.3']:probe('pad'+str(wk)+t,big() if wk else None,starters,wk,t,'pad',True)
  if group=='edges':
   for wk in [False,True]:
    for t in ['(2+1)',',5','+3',' 7','.5']:
     for a in ['ReturnKey','Tab','click']:
      probe('start-'+str(wk)+t.replace(' ','space')+a,big() if wk else None,starters,wk,t,a)
