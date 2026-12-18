from window import *
def panel(d):
 l=d['nodes']()
 print('panel',d['tag'],l[0]['bounds'],[(n['path'].split('.')[-1],n.get('bounds'),n.get('text')) for n in l if n['path'].split('.')[-1] in ['measure','body_mass','mass_note','status','build_state']],flush=True)
 d['rc']('grab','out='+str(d['folder']/'panel.png'))
def visit(which,mode,name,width,tag,action=panel):
 os.environ['TEST_SIZE']=str(width)+'x1050@1'
 if name in ['Nested','DoubleBad','Both','Hidden','Long','BothBad']:os.environ['ROW']='Chamfer 1'
 else:os.environ.pop('ROW',None)
 go(which+':'+mode+':'+name+'@'+str(width)+'_'+str(tag),action)
if __name__=='__main__':
 for w in (1320,760,483):
  for n in ['round-1-lin40','Failch','Failfil','Failcut','Both','Hidden','Nested','DoubleBad','Long','BShell']:
   visit('h','m' if n=='BShell' else 'a',n,w,2)
 for j in range(8):visit('b','a','Failch',1320,j)
