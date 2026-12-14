from ui import *
from collections import Counter
checks='trace-windows quick-windows early-windows inv0 inv1 fixed-windows inventory inventory2 fastinv drags released'.split()+sys.argv[1:]
pids=[]
for name in checks:
    output=(r/(name+'.txt')).read_text()
    assert not re.search('Traceback|AssertionError',output),name
    pids+=re.findall('quit (\\d+) exit 0 pgrep gone True',output)
folders=list((r/'windows').iterdir())
recorded=[]
for folder in folders:
    txt=(folder/'app.log').read_text(errors='replace')
    pid=re.search(r'\[makepad-remote\] pid=(\d+)',txt)[1]
    assert 'remote quit' in txt, folder
    recorded.append(pid)
assert Counter(pids)==Counter(recorded),(Counter(pids)-Counter(recorded),Counter(recorded)-Counter(pids))
print(len(pids),'starts, corresponding remote quits, exit 0, pgrep gone')
def readings(prefix):
    result=Counter()
    for name in ['mixed','bothlong','bothsplit']:
        target='660' if name=='bothsplit' else '1200'
        for i in range(3):
            folder=r/'windows'/(prefix+str(i)+'-'+name)
            assert 'volume '+str(int(target)*3)+' mm3' in (folder/'solid.txt').read_text()
            sample=sorted(folder.glob('sample*.txt'))
            back=sorted(folder.glob('back*.txt'))
            def state(path):
                found=re.findall(r'(?:closed outline, area (\d+) mm2|static_text "(updating\.\.\.)")',path.read_text())
                assert len(found)==1,(path,found)
                return ''.join(found[0])
            values=list(map(state,sample))
            returns=list(map(state,back))
            assert len(values)==32 and values[-1]==target and returns==[target]*5
            wait=values.count('updating...')
            assert values==['updating...']*wait+[target]*(32-wait),values
            print(folder.name,Counter(values),len(returns),'returns',Counter(returns))
            result.update(values)
            result['returns']+=len(returns)
    print(prefix,result,'samples',sum(result.values())-result['returns'])
readings('repaired')
