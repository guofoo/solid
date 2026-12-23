from read import *
import re
names={'final-review':208,'main-one':0,'final-mechanism':3888,'join':'6 + refusal','scale-family':26,'scale-final':26,'out-max':14,'out-old':1942,'out-skin':1942,'out-area':1942,'out-free':1942,'out-gap':9,'out-mirror':4,'out-union':4,'volumes':39,'search':376,'mechanism':3888,'main-one2':30,'check-tracked':237,'main-tracked':237,'head-tracked':237,'head-review':208,'first-review':208,'scale':12,'join2':6,'join3':1,'join4':1,'check-trim':14,'prices-strip':1326,'prices-rail':1942}
with (w/'ledger.tsv').open('w') as out:
 print('date_PST name exit seconds passed_failed_ignored rows command'.replace(' ','\t'),file=out)
 commands={line.split()[3]:' '.join(line.split()[4:]) for line in (w/'commands').read_text().splitlines()}
 for line in (w/'runs.tsv').read_text().splitlines():
  if not line:continue
  stamp,name,code,secs,count=line.split('\t')
  printed=(w/(name+'.out')).read_text()
  n=names.get(name,printed.count('ROW\t') or '-')
  print(stamp,name,code,secs,count,n,commands.get(name,'-'),file=out,sep='\t')
with (w/'takeouts.tsv').open('w') as f:
 print('change\tpanic\tmessage',file=f)
 for file in sorted(w.glob('out-*.out')):
  lines=file.read_text().splitlines()
  for i,line in enumerate(lines):
   if 'panicked at' in line:
    print(file.stem,line,lines[i+1],file=f,sep='\t')
with (w/'main-mesh.tsv').open('w') as f:
 print('plane upright skin turn_axis angle dir gap case x_lo x_hi near total'.replace(' ','\t'),file=f)
 for line in (w/'main-one2.out').read_text().splitlines():
  if 'BOX ' in line:
   k,v=line.split('BOX ',1)[1].split(' [')
   print(k,*v.replace(']','').replace(',','').split(),file=f,sep='\t')
with (w/'join.tsv').open('w') as f:
 print('run gap exact area_miss doubt'.replace(' ','\t'),file=f)
 for run in ['join','join2','join3','join4']:
  for line in (w/(run+'.out')).read_text().splitlines():
   if line.startswith('JOIN '): print(run,*line.split()[1:],file=f,sep='\t')
