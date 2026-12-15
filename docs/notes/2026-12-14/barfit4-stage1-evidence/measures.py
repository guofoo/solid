from driver import *
from collections import Counter,defaultdict
import csv,math,functools
windows=report/'windows'
def table(name,records):
 with (report/(name+'.tsv')).open('w') as f:
  writer=csv.DictWriter(f,fieldnames=list(records[0]),delimiter='\t',lineterminator='\n')
  writer.writeheader();writer.writerows(records)
def node(t,k):
 m=re.search(r' #'+k+r' static_text "(.*)" (.*)',t)
 if not m:return '',0,0,0,0
 bounds=list(map(int,re.findall(r'\d+',m[2])))
 return (m[1],*(bounds or [0,0,0,0]))
def status(t):return node(t,'1da')[0]
def textat(d,tag):return (d/(tag+'.txt')).read_text()
def join(*parts):
 out=''
 for s in parts:
  if not s:continue
  if out:out+=' ' if out[-1] in '?.!' else '. '
  out+=s
 return out
more='There is more: select a marked row in the tree to read it'
class Metric:
 def __enter__(self):
  self.p=sp.Popen([report/'layout'],stdin=sp.PIPE,stdout=sp.PIPE,text=True)
  return self
 def __exit__(self,*a):
  self.p.stdin.close();self.p.wait(timeout=hang)
 @functools.lru_cache(None)
 def shape(self,s,wd=760):
  assert '\n' not in s
  self.p.stdin.write(str(wd-19)+'\t'+s+'\n');self.p.stdin.flush()
  advance,lines,last=self.p.stdout.readline().split()
  return float(advance),int(lines),float(last)
 def hint(self,s,wd=760):
  advance,lines,_=self.shape(s,wd)
  room=wd-29-advance
  return min(381,round(room)) if room>=48 and lines==1 else 0
 def fits(self,s,pieces,wd=760):
  if self.shape(join(s,*pieces),wd)[1]<=3:return len(pieces)
  for i in range(len(pieces)):
   if self.shape(join(s,*pieces[:i+1],more),wd)[1]>3:return i
  return len(pieces)
 def note(self,s,n,wd=760):
  adv,lines,last=self.shape(s,wd)
  beside=wd-23-last
  below=self.shape(n,wd)[0]>beside and lines<3
  room=wd-19 if below else beside
  if self.shape(n,wd)[0]<=room:return n,lines+int(below)
  for k in reversed(list(re.finditer(' ',n))):
   cut=n[:k.start()]+'…'
   if self.shape(cut,wd)[0]<=room:return cut,lines+int(below)
  return '',0
def validate():
 errors=[];diffs=[];tot=0
 with Metric() as m:
  for path in windows.glob('*/*.txt'):
   if path.name=='trace.txt':continue
   t=path.read_text();w=re.search('0,0 (\\d+)x',t[:140]);s,x,y,b,h=node(t,'1da')
   if not w or not s:continue
   wd=int(w[1]);adv,n,last=m.shape(s,wd);tot+=1
   if n!=round(h/19):errors.append([str(path.relative_to(report)),s,wd,h,n])
   hint=node(t,'1e0')
   if hint[0].startswith('Drag: orbit') and abs(m.hint(s,wd)-hint[3])>1:diffs.append((str(path.relative_to(report)),s,wd,hint[3],m.hint(s,wd)))
 print('checked',tot,'lines disagree',len(errors),'hint errors >1',len(diffs))
 (report/'differences.txt').write_text('\n'.join(str(v) for v in errors+diffs))
if __name__=='__main__':validate()
