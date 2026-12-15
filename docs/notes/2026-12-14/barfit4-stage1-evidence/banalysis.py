from measures import *
from bclass import opened
def group(t):
 if opened(t):return 'open'
 n=node(t,'1db')[0]
 return ('cut' if n.endswith('…') else 'whole') if n else 'missing'
def readcell(d,f,wd,expected,m):
 t=textat(d,f);s,x,y,b,h=node(t,'1da');n,nx,ny,nb,nh=node(t,'1db')
 statuslines=round(h/19); line=1+round((ny-y)/19) if n else 0
 want,place=m.note(s,expected,wd) if not opened(t) else ('',0)
 out=group(t)
 if out=='missing':out='lost' if want else 'no fit'
 if n and (n!=want or line!=place):print('mismatch',d.name,f,n,line,want,place)
 return dict(window=d.name,width=wd,action=f,outcome=out,status_lines=statuslines,readout_line=line,used=max(line,statuslines),free=3-max(line,statuslines),possible_line=place,possible_total=max(statuslines,place),status=s,readout=n,possible=want)
def analyze():
 cells=[];hands=[]
 with Metric() as m:
  for d in sorted(windows.glob('B-*')):
   wd=int(d.name.split('-')[-1]);tag=re.search('B-(plain|receipt|one|three|late)',d.name)[1]
   kind=re.search('(under|mixed|full)-',d.name)[1]
   expected=node(textat(windows/('B-plain'+kind+'-1320'),'finish'),'1db')[0]
   for f in ['escape','return','save','finish','repeat','row','extrude']:
    cell=readcell(d,f,wd,expected,m)
    first=textat(d,f+'-immediate')
    cell.update(kind=kind,case=tag,prior=status(textat(d,f+'-before')),early=group(first),early_status=status(first),early_note=node(first,'1db')[0])
    cells.append(cell)
  for d in sorted(windows.glob('hand-*')):
   if not (d/'repeat.txt').exists():continue
   tag,wd,k=d.name.split('-')[1:]
   expected=node(textat(d,'repeat'),'1db')[0]
   if not expected or '…' in expected:
    t=textat(d,'repeat')
    expected=node(textat(windows/('hand-'+tag+'-1320-'+k),'repeat'),'1db')[0]
   for f in ['first','repeat']:
    cell=readcell(d,f,int(wd),expected,m)
    cell.update(circles=k,case=tag,prior=status(textat(d,'escape')),early=group(textat(d,'early')),constraint=node(textat(d,f),'130')[0])
    hands.append(cell)
 table('B',cells)
 for c in [cells,hands]:
  if not c:continue
  print(len(c),Counter((r['action'],r['outcome']) for r in c))
  print('loss',Counter((r['action'],r['case'],r['early']) for r in c if r['outcome']=='lost'))
  print('no fit or cut',[(r['window'],r['action'],r['outcome']) for r in c if r['outcome'] in ['no fit','cut']])
  print('free',Counter((r['action'],r['free']) for r in c if r['outcome']=='lost'))
 if hands:table('B-hand',hands)
if __name__=='__main__':analyze()
