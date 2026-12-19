from extra import *
base=Path(os.environ['THIRD'])
def write_end(w,m):
 z=w.write(m)
 i=data(z)['items'][-1]
 print('STATE',w.label,m,i['name'],i.get('chamfer'),i.get('pick_names'))
 return z
def frozen(src,tree,key,holder='Edge break'):
 lab='freeze-'+tree+'-'+key
 code={'main':True,'tag':'tag','head':False}[tree]
 with win(src,lab,code) as w:
  w.focus(holder,'start');write_end(w,'before')
  w.focus('Box 1','box');getfield(w,'name','Base plate');w.focus(holder,'base');write_end(w,'base')
  w.focus('Hole 1','hole');getfield(w,'name','Ports');w.focus(holder,'ports');write_end(w,'ports')
  w.focus('Sketch 1' if key!='collision' else 'Rails East','sketch');getfield(w,'name','Box 1');w.focus(holder,'reused')
  w.press('Undo');w.focus(holder,'undo');w.press('Redo');w.focus(holder,'redo');z=write_end(w,'saved')
 checkback(z,lab,holder,code)
def oldedit(action,tree):
 lab='beyond-'+action+'-'+tree
 code=True if tree=='main' else 'tag'
 row='Chamfer 1'
 src=E/('side-double/one.solid' if action=='second' else 'collision/saved.solid')
 with win(src,lab,code) as w:
  w.focus(row,'before')
  if action=='second':
   w.focus('Linear Pattern 1','rename');getfield(w,'name','Inner rails')
   w.press('Inner rails','Remove Feature');w.stable();w.show('action')
  elif action=='edit':getfield(w,'param0','0.5')
  elif action=='replace':
   w.view('Top',math.sqrt(5600));w.focus(row,'tool');w.press('Use Pick');w.stable();w.show('using')
   w.hit(-12,0);w.stable();w.show('picked')
   w.key('ReturnKey');w.stable();w.show('done')
  w.focus(row,'after');z=write_end(w,'saved')
 with win(z,lab+'-back') as w:
  w.focus(row,'back');q=write_end(w,'second');print('EQUAL',lab,q.read_bytes()==z.read_bytes())
def run(case):
 if case=='freeze':
  for tree in ['head','main','tag']:
   for key in ['collision','rename']:
    try:frozen(E/('old-main-'+key)/'saved.solid',tree,key)
    except Exception:traceback.print_exc()
  for tree in ['head','main']:
   try:frozen(E/'rename/saved.solid',tree,'intact','Chamfer 1')
   except Exception:traceback.print_exc()
   try:frozen(base/'parent-rename/saved.solid',tree,'legacy','Chamfer 1')
   except Exception:traceback.print_exc()
 else:
  for tree in ['main','tag']:
   try:oldedit(case,tree)
   except Exception:traceback.print_exc()
if __name__=='__main__':
 for case in sys.argv[1:]:run(case)
