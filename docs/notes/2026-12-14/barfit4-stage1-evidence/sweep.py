from driver import *
import sys
def bar(t):
 return [l.strip() for l in t.splitlines() if re.search(' #1d[ab] static_text| #1e0 static_text',l)]
def record(w,name,grab=False,t=None):
 t=t or w.ui();(w.folder/(name+'.txt')).write_text(t)
 if grab:w.rc('grab','out='+str(w.folder/(name+'.png')))
 print(w.folder.name,name,' '.join(bar(t))[:260],flush=True)
 return t
def rows(t):
 return re.findall(r'^    #\w+ button "([^"]+)" focusable',t,re.M)
def ready(w):
 return w.wait(lambda t:('Opened case.solid' in t or 'Could not' in t or 'Cannot open' in t) and not busy(t))
def busy(t):
 return re.search('checking exact|building geometry|\(checking\)|being checked|checking the part|updating geometry|checking geometry|solving sketch|building the part',t,re.I)
def size(w,width,h=820):
 w.rc('resize','w='+str(width),'h='+str(h))
def inspect(doc):
 with window('scan'+doc,parts/(doc+'.solid')) as w:
  size(w,760)
  t=record(w,'load',False,ready(w))
  print(rows(t),flush=True)
  for j,name in enumerate(rows(t)):
   if ' (' in name:
    w.press(name)
    t=record(w,str(j),True)
    print([l[:110] for l in t.splitlines() if '#135 ' in l or '#130 ' in l],flush=True)
if __name__=='__main__':
 for doc in sys.argv[1:]:inspect(doc)
