from analyze import *
different=set()
copies={}
for line in open(p/'sharedTracked.out'):
 if 'STARTROW ' in line:id=line.strip().split('STARTROW ')[-1]
 if line.startswith('DIFF '):different.add(id)
 if line.startswith('REUSE\t'):
  _,id,source=line.strip().split('\t')
  copies[id]=source
  if source in different:different.add(id)
print('reused',len(copies),'replay',len(different))
(p/'replay').write_text('\n'.join(sorted(set(i.rsplit('#',1)[0] for i in different))))
if len(sys.argv)>1:
 for name in 'ETD':
  data=read('sharedTracked')
  if different:
   more=read(name+'Replay')
   assert different<=set(more)
   data.update(more)
  with open(p/(name+'Tracked.out'),'w') as f:
   for id,r in data.items():print('DATA',*r.values(),sep='\t',file=f)
 compare(['baseTracked','ETracked','TTracked','DTracked'],True)
