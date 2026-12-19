from more4 import *
def stable(w):
 idle(w)
 until(lambda:w.rc('settled'),lambda s:'"settled":true' in s,'all input answered')
 idle(w)
def history(w,held,f,dest,op):
 fixed(w)
 if f=='size':w.size()
 if dest=='edge':node={'bounds':[100,740,20,18]}
 elif dest=='row':node=w.button('Sketch 1')
 elif dest=='property':node=next(n for n in w.nodes() if n['role']=='button' and 'Vertical:' in n['name'])
 else:node=w.button(dest)
 w.enter('12',f,None)
 w.rc('key','c=ReturnKey')
 if not held:stable(w);readextra(w,'received')
 w.hit(node,fast=True)
 if op!='fast':
  readextra(w,'first');stable(w);readextra(w,'pressed')
 if op!='none':
  for c in '40':w.text(c,True)
 readextra(w,'early');stable(w);readextra(w,'after');w.grab('end')
 w.save()
if __name__=='__main__':
 for field in ['size','value']:
  for dest in sys.argv[1:] or ['row','edge','property','Fit','Line','Pick']:
   for op in (['fast','slow','none'] if dest in ['row','edge'] else ['none','fast']):
    for h in [False,True]:
     probe('-'.join(['early' if h else 'late',field,dest,op]),heavy(200),history,h,field,dest,op)
