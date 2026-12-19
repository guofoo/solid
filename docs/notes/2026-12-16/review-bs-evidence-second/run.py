from pathlib import Path
import os,subprocess,sys,re,json
here=Path(__file__).resolve().parent
root=Path.cwd()
project=here/'head'
main=here/'main'
def now():return int(subprocess.check_output(['date','+%s']))
def timed(label,args,folder=None):
    env=dict(os.environ,CARGO_BUILD_JOBS='4',RUST_TEST_THREADS='4')
    if folder:env['CARGO_TARGET_DIR']=str(folder/'target')
    args=list(map(str,args))
    print(label,args,flush=True)
    out=here/(label+'.txt')
    assert not out.exists()
    with out.open('w') as stream:
        start=now()
        status=subprocess.run(args,cwd=folder or root,env=env,stdout=stream,stderr=subprocess.STDOUT).returncode
        end=now()
    result=out.read_text()
    totals=[list(map(int,m)) for m in re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',result)]
    counts='/'.join(str(sum(column)) for column in zip(*totals))
    if 'demos:' in result:counts=result.strip().splitlines()[-1]
    line='\t'.join(map(str,(label,start,end,end-start,status,counts,' '.join(args))))
    with (here/'ledger.tsv').open('a') as file:print(line,file=file)
    print(line,flush=True)
    return status
def archive(path,rev):
    if not (here/'mp').exists():(here/'mp').symlink_to((root.parent/'mp').resolve(),target_is_directory=True)
    path.mkdir()
    with subprocess.Popen(['git','archive',rev],stdout=subprocess.PIPE) as src:
        subprocess.run(['tar','-x','-C',path],stdin=src.stdout,check=True)
        assert src.wait()==0
build='cargo build --release --offline -p solid -p solid-remote-client'.split()
test='cargo test --release --offline -p solid'.split()
binary=test+['--bin','solid','--']
viewport='cargo test --release --offline -p solid-viewport'.split()
def apply(folder,diff,reverse=False):
    subprocess.run(['git','apply']+(['-R'] if reverse else [])+[diff],cwd=folder,check=True)
if __name__=='__main__':
    for task in sys.argv[1:]:
        if task=='archive':
            archive(project,'546a5611')
            archive(main,'a975a274')
        if task=='undo':
            delta=here/'recovery.diff'
            delta.write_bytes(subprocess.check_output(['git','diff','7fe954fa','7fe954fa^','--','app/src/replies.rs']))
            apply(project,delta)
            try:assert timed('build-reverted',build,project)==0
            finally:apply(project,delta,True)
        if task=='main':assert timed('build-main',build,main)==0
        if task=='runs':
            for label,args in [('norun',test+['--no-run']),('build',build),('entry',binary+['editor_entry::']),('gate',binary+['edit_gate::']),('fields',test+['--','fields::']),('bars',test+'-- bar_answers:: bar_fit:: bar_history:: finish::reach_table:: tests::toolbar_wrap::'.split()),('guards',test+'-- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::'.split()),('viewport',viewport),('demos',['tools/gate/demos.sh']+['demos/v0.'+str(i)+'.sh' for i in [3,5,8,10,12,14,17,19,22,28,31,33,34]])]:
                timed(label,args)
