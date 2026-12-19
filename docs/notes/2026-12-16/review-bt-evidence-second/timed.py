import subprocess as sp,os,sys,pathlib,re,shlex
R=pathlib.Path(os.environ["REVIEW"])
def run(label,args,cwd=None,env=None):
 def date():return int(sp.check_output(["/bin/date","+%s"]))
 start=date()
 p=R/(label+".txt")
 with p.open('w') as f:
  result=sp.run(args,stdout=f,stderr=sp.STDOUT,cwd=cwd,env=env)
 end=date()
 out=p.read_text(errors='replace')
 counts=re.findall(r'(\d+) passed; (\d+) failed; (\d+) ignored',out)
 line='\t'.join(map(str,[label,start,end,end-start,result.returncode,tuple(map(sum,zip(*[list(map(int,x)) for x in counts]))) if counts else '-',shlex.join(args)]))
 with (R/'runs.tsv').open('a') as f:print(line,file=f)
 print(line,out[-450:],flush=True)
 return result.returncode
if __name__=='__main__':sys.exit(run(sys.argv[1],sys.argv[2:]))
