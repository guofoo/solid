import subprocess as sp,os,sys
from pathlib import Path
base=Path(__file__).parent
def stamp():return int(sp.check_output(['date','+%s']))
def run(name,args):
 t=stamp()
 print(name,t,' '.join(args),flush=True)
 with (base/(name+'.txt')).open('w') as f:
  result=sp.run(args,stdout=f,stderr=sp.STDOUT)
 info=f'{name}\t{t}\t{stamp()-t}\t{result.returncode}\t{" ".join(args)}'
 print(info,flush=True)
 with (base/'runs.tsv').open('a') as f:print(info,file=f)
 return result.returncode
if __name__=='__main__':sys.exit(run(sys.argv[1],sys.argv[2:]))

