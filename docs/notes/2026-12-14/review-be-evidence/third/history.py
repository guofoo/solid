import subprocess as sp,json
def git(*args):return sp.check_output(['git',*args])
for rev in ['dccba2b2^','eb8a3a15^','v0.34.4']:
 entries=git('rev-list','--objects',rev).decode().splitlines()
 count=docs=refs=0
 for row in entries:
  if ' ' not in row:continue
  blob,name=row.split(' ',1)
  if not name.endswith(('.solid','.solid.unchecked')):continue
  raw=git('cat-file','blob',blob)
  count+=1
  if b'"loft"' not in raw:continue
  try:d=json.loads(raw)
  except ValueError: continue
  lofts={i['id'] for i in d.get('items',[]) if 'loft' in i}
  if not lofts:continue
  docs+=1
  def walk(x):
   if isinstance(x,dict):
    if x.get('item') in lofts and 'role' in x:yield (x['role'],[p.get('role') for p in x.get('parents',[])])
    for v in x.values():yield from walk(v)
   elif isinstance(x,list):
    for v in x:yield from walk(v)
  faces=list(walk(d))
  if faces:refs+=1;print(rev,blob,name,faces[:3])
 print('TOTAL',rev,count,docs,refs)
