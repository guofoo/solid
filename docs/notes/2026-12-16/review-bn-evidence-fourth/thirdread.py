from blocked import *
def drafts(w,t,m):
 w.line();w.press('Dimension')
 if m=='after':w.at(25,20)
 if m=='picks':w.press('Pick');w.at(25,20)
 w.size();w.enter(t,'size',None)
 if m=='tool':w.press('Circle');w.state('switch');w.press('Dimension')
 if m=='picks':w.press('Dimension')
 else:
  if m!='after':w.at(25,20)
  w.at(25,12)
 w.state('draft')
 if m=='empty':w.at(-45,-45)
 elif m=='next':w.press('Line')
 elif m=='esc':w.key('Escape')
 elif m=='keep':pass
 else:w.key('ReturnKey')
 idle(w);w.state('result');w.save()
def fixed(w,pending=''):
 start(w);w.press('Dimension');w.click(757,278)
 if pending:w.size();w.enter(pending,'size',None)
 w.click(650,477);w.state('fixed')
def refused(w,t,f,act):
 if t=='12':fixed(w)
 else:prepare(w,True)
 if f=='size':w.size()
 w.enter(t,f,None);w.key('Tab' if act=='Tab' else 'ReturnKey')
 idle(w);s=w.state('no')
 if act=='correct':
  w.size();w.state('refocus');w.key('KeyA','logo=1');w.enter('40' if t=='12' else '16','size')
 elif act=='repeat':
  w.enter('abc',f);idle(w);w.state('again');w.enter('16',f)
 elif act=='empty':w.click(950,354)
 elif act=='undo':w.press('Undo');idle(w);w.state('undo');w.press('Redo')
 elif act=='tool':w.press('Line')
 elif act=='circle':w.click(435,417)
 idle(w);w.state('after');w.save()
def probe(tag,src,fun,*args):
 try:
  with session(os.environ.get('PREFIX','r3')+'-'+tag,src) as w:fun(w,*args)
 except Exception:traceback.print_exc()
if __name__=='__main__':
 for mode in sys.argv[1:]:
  if mode=='draft':
   for t,actions in [('18',['first','after','picks','esc','empty','tool','next']),('abc',['first','empty','esc']),('0',['after','empty']),('10',['first','empty']),('12.3456789',['first']),('1/0',['first'])]:
    for a in actions:probe('draft-'+a+t.replace('/','d'),None,drafts,t,a)
   def held_draft(w):fixed(w,'12');w.key('ReturnKey');idle(w);w.state('result');w.save()
   probe('fixdraft',fixture(),held_draft)
  if mode=='retry':
   for f in ['size','value']:
    for t in ['0','-3','abc','1/0','12']:
     for a in ['correct','Tab']+(['repeat','empty','tool','undo','circle'] if t=='0' else []):
      probe('-'.join(['fail',f,t.replace('/','d'),a]),fixture() if t=='12' else big(),refused,t,f,a)
