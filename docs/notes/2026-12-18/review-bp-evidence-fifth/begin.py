from flow import *
fourth=Path(os.environ['FOURTH'])
ch='Chamfer 1'
codes={'head':False,'main':True,'tag':'tag'}
def grid(k,tree,src):
 lab='grid-'+k+'-'+tree
 with win(src,lab,codes[tree]) as w:
  w.focus(ch,'pick');z=write_end(w,'saved')
 checkback(z,lab,ch,codes[tree])
def first(inner):
 lab='side-double' if inner else 'rename'
 with win(fourth/lab/'before.solid',lab) as w:
  w.focus(ch,'before')
  row='Mirror 1' if inner else 'Linear Pattern 1'
  if not inner:
   change(w,row,'Locating lugs');row='Locating lugs'
  w.press(row,'Remove Feature');w.focus(ch,'removed');write_end(w,'one' if inner else 'saved')
if __name__=='__main__':
 for inner in [False,True]:
  try:first(inner)
  except Exception:traceback.print_exc()
 for k in ['mixedlong','wrongdup','mixedshort','shortbad','uncounted']:
  src=fourth/('kind-head-'+k+'-input.solid')
  for tree in codes:
   try:grid(k,tree,src)
   except Exception:traceback.print_exc()
