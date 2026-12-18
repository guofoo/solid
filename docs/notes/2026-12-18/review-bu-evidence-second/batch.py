from window import *
base=sys.argv[1]
if base=='h':
 for i in range(2,9):go('h:m:BShell@'+str(i))
else:
 for name in ['BShell','Double','Sliver']:go('b:'+('m' if name=='BShell' else 'a')+':'+name)
for f in sorted((p/'parts').glob('*-*.solid')):
 typ,k,op=f.stem.split('-',2)
 if op.startswith('shell') and (k not in ('1','2') or op!='shell-1-1'):continue
 if typ.startswith('twin') and base=='b':continue
 if k in ('0.01','100'):continue
 tag=base+':'+('m' if typ in ['revolve','box','sweep','sweepR','W30','W150'] else 'a')+':'+f.stem
 if (p/'ui'/tag.replace(':','_')).exists():continue
 go(tag)
