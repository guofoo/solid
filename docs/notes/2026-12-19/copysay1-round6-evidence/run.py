import subprocess as sp,sys,os,re,json
from pathlib import Path
folder=Path(os.environ["R"])
os.environ.update(CARGO_BUILD_JOBS="4",RUST_TEST_THREADS="4",MAKEPAD_HIDE_WINDOWS="1")
def now():return int(sp.check_output(["date","+%s"]))
def run(label,command):
    start=now()
    print(label,command,start,flush=True)
    with (folder/(label+".out")).open("w") as f:
        code=sp.run(command,stdout=f,stderr=sp.STDOUT).returncode
    end=now()
    text=(folder/(label+".out")).read_text(errors="replace")
    runs=re.findall(r'test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;',text)
    counts=[sum(map(int,c)) for c in zip(*runs)]
    record=[label,command,start,end,code,counts,end-start]
    with (folder/"runs.jsonl").open("a") as f: print(json.dumps(record),file=f)
    print(record,flush=True)
    return code
if __name__=="__main__":sys.exit(run(sys.argv[1],sys.argv[2:]))
