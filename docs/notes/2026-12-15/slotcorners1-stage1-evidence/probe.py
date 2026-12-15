from driver import *
with window('length-probe'):
 slot();print(fields());snap('pick');s=save('base')
 print(s); n,short=fields()[-1];print(len(short),len(oldslot),oldslot[len(short):])
 for label,old in [('short',short),('full',oldslot)]:
  print(put(-1,newslot,old,False))
  t=remote('ui','node='+n,'json=1'); print(t[:1100]); (W.dir/(label+'-before.json')).write_text(t)
  key();settle();print(status());snap(label);s=save(label); print(s['points'])
