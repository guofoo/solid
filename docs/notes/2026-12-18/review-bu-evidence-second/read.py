import os,json,sys
from pathlib import Path
p=Path(os.environ['SECOND'])
def tree(tag,s='last'):
 for z in range(100):
  try:return json.load(open(p/('ui/'+tag+'/'+s+'.json')))['trees'][0]['nodes']
  except ValueError:continue
if __name__=='__main__':
 for k in sys.argv[1:]:
  for n in tree(k):
   if 'Chamfer' in str(n.get('name','')) or n['path'].split('.')[-1] in ['measure','status','build_state','param0','view','viewport'] or n.get('name') in ['Undo','Redo','Fit','Front','Save']: print(k,n['path'].split('.')[-1],n.get('text'),n.get('name'),n['bounds'])
