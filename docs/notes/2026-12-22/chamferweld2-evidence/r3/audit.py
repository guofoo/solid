from price import *
cmds=(w/'commands').read_text().splitlines()
runs=(w/'runs.tsv').read_text().splitlines()
with (s/'runs3.tsv').open('w') as f:
 print('date_start','run','exit','seconds','pass/fail/ignored_or_count','rows_printed','misses','command',sep='\t',file=f)
 for line,cmd in zip(runs,cmds):
  stamp,tag,code,secs,count=line.split('\t')
  prefix=stamp+' '+tag+' '
  assert cmd.startswith(prefix)
  rs=full(tag) if ' --test chamfer_weld -- ' in cmd else {}
  bad=sum(r[0]!='failed' and r[11]=='false' for r in rs.values())
  if tag.endswith('-build'):count='1 example'
  print(stamp,tag,code,secs,count,len(rs) or '-',bad if rs else '-',cmd[len(prefix):],file=f,sep='\t')
print(len(runs),len(cmds))
