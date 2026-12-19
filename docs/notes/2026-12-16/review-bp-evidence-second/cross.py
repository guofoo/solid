from extra import *
def cross():
 for name in ['fresh-ready/saved','legacy/before','legacy/saved','linear/saved','near/saved','rename/middle','rename/saved','side-double/saved','side-rev/saved','side-marker/saved']:
  p=E/(name+'.solid');q=E/('parent-'+name+'.solid')
  print('compared',name,p.stat().st_size,q.stat().st_size,p.read_bytes()==q.read_bytes())
  for b,src in [(True,p),(False,q)]:
   lab=('to-main-' if b else 'to-head-')+name.replace('/','-')
   row=data(src)['items'][-1]['name']
   with win(src,lab,b) as w:
    w.focus(row,'cross')
    z=w.write('second')
    print('identical',lab,src.read_bytes()==z.read_bytes())
if __name__=='__main__': cross()
