from run import *
def task(label,script,args,binpath=None):
    settings=os.environ.copy()
    if binpath:settings['RVBIN']=str(binpath)
    print(label,now(),flush=True)
    with (here/(label+'.txt')).open('x') as output:
        result=subprocess.run(['python3',here/(script+'.py')]+args,stdout=output,stderr=subprocess.STDOUT,env=settings)
    print(label,now(),result.returncode,flush=True)
if __name__=='__main__':
    for job in sys.argv[1:]:
        if job=='changes':
            task('changes','stock',['head','diff']+[x+'-'+a for x in 'size recover pattern suppress unsuppress roll forward rename other'.split() for a in ['undo','redo']])
        if job=='main':
            b=here.parent/'main/target/release'
            task('main-side','point',['main','named-after','shell-after'],b)
            task('main-save','savecase',['main','483'],b)
            task('main-retry','quickretry',['main','finish-release','select-diam'],b)
        if job=='recovery':
            task('features','point',['test','fillet-before','fillet-during','fillet-after','named-after','shell-after','named-during','shell-during','chamfer-after','hole-after'])
        if job=='routes':
            for k in ['guide','diam','stair']:task(k,'routes',['six',k])
        if job=='br':task('replays','replay',['bs']+[str(w)+'-'+x for w in [760,1000,1320] for x in ['doubleat1','double','Fillet','Sketch on Face','Measure','field','menu']])
