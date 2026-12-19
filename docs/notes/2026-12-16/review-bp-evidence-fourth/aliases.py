from flow import *
def replay(key,first,second):
 lab='names-'+key;ch='Chamfer 1';row='Linear Pattern 1'
 src=E/('side-double/before.solid' if second else 'rename/before.solid')
 with win(src,lab) as w:
  if second:
   change(w,row,first)
   change(w,'Mirror 1',second if second!=first else 'Temporary')
   if first==second:
    change(w,first,'Earlier')
    change(w,'Temporary',second)
   w.press(second,'Remove Feature');w.focus(ch,'one');write_end(w,'one')
   if first==second:change(w,'Earlier',first)
  else:change(w,row,first)
  w.focus(ch,'before');w.press(first.strip(),'Remove Feature');w.focus(ch,'gone')
  if key=='reuse':
   change(w,'Sketch 1',first);w.focus(ch,'reused')
  if key=='reuse-old':
   change(w,'Hole 1',first);w.focus(ch,'reused')
  z=write_end(w,'saved')
 def convert(z,suff):
  with win(z,lab+suff+'-old',True) as w:
   w.focus(ch,'old');getfield(w,'name','Bevel');w.focus('Bevel','changed');q=write_end(w,'saved')
  with win(q,lab+suff+'-back') as w:
   w.focus('Bevel','returned');sec=write_end(w,'second');print('EQUAL',key,suff,q.read_bytes()==sec.read_bytes())
 convert(z,'')
 if second:convert(E/lab/'one.solid','-one')
if __name__=='__main__':
 for k,a,b in [('prefix','Rails','Rails East'),('prefixrev','Rails East','Rails'),('suffix','Rails','Other Rails'),('suffixrev','Other Rails','Rails'),('same','Rails','Rails'),('mark','Rails (removed) East',None),('mark2','(removed)',None),('space','Rails ',None),('two','Rails  East',None),('bracket','[Rails (owner removed)] East',None),('reuse','Rails',None),('reuse-old','Rails',None)]:
  try:replay(k,a,b)
  except Exception:traceback.print_exc()
