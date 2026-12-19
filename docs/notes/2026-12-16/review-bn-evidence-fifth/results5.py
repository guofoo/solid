from review import *
import collections
def windows(glob):
 for root in sorted((D/'windows').glob(glob)):
  yield root.name,root
def states(root):
 return {s['step']:s for s in map(json.loads,(root/'states').read_text().splitlines())}
def file(root):return json.loads((root/'saved.json').read_text())
def sk(root):return file(root)['items'][0]['sketch']
def disk(root):return [c['value'] for c in sk(root)['constraints'] if 'value' in c]
def compare(prefix,other,glob):
 pairs=[];fails=[]
 for n,x in windows(prefix+'-'+glob):
  y=x.parent/(other+n[len(prefix):])
  if not (x/'saved.json').exists() or not (y/'saved.json').exists():continue
  pairs.append(n)
  if file(x)!=file(y):fails.append(n)
 print(prefix,other,glob,len(pairs),'mismatch',fails)
def summary():
 lines=(D/'quits').read_text().splitlines()
 groups=collections.Counter()
 for l in lines:
  n=l.split(' ')[0]
  groups['28549000' if n.startswith('fourth') else '3a4e2870' if n.startswith('main') else '2e40edb0' if n.split('-')[0] in ['prior','base','control','plain','also','renamebase','freebase','shiftbase','renumberbase'] else '718de9eb']+=1
 print('WINDOWS',len(lines),groups)
 for f in sorted(D.glob('*.times')):
  rows=f.read_text().splitlines()
  if len(rows)<2:continue
  o=f.with_suffix('.out').read_text()
  print(f.stem,int(rows[1].split()[0])-int(rows[0].split()[0]),rows[1].split()[2:],re.findall('^test result: (?:ok|FAILED)\\. (\\d+) passed; (\\d+) failed; (\\d+) ignored',o,re.M)[:1],re.findall(r'^error.*',o,re.M)[:1])
 for pre in ('fourth','main'):
  compare('live',pre+'new','ordinary-*')
  compare('live',pre+'new','draw-*')
  compare('clear',pre+'clear','ordinary-*')
  compare('free',pre+'new','ordinary-free*')
 for p,o,g in [('mainnew','control','wheelpoint-*'),('mainnew','control','predrag-*'),('mainnew','base','short-*'),('mainnew','renamebase','tree-*'),('mainnew','shiftbase','moving-*')]:compare(p,o,g)
 for n,x in windows('live-*-True'):
  y=x.parent/(n[:-4]+'False')
  if y.exists():
   a,b=[states(r) for r in (x,y)]
   keys=[i for i in a['after'] if a['after'][i]!=b['after'][i]]
   if keys or file(x)!=file(y):print(n,'unequal',keys,file(x)==file(y))
if __name__=='__main__':summary()
