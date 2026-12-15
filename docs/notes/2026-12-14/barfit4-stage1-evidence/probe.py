from driver import *
n=Path(os.environ['NOTES'])
p=n/'by-hand-16-parts'
def save(a,name):
 (parts/(name+'.solid')).write_text(json.dumps(a))
a=json.loads((p/'now-f2.solid.unchecked').read_text())
a['items']=a['items'][:7]; a['items'][6]['pattern']['count']=6
save(a,'pattern')
with window('probe',parts/'pattern.solid') as w:
 print(w.rc('gpu','device'))
 w.rc('resize','w=760','h=820')
 w.wait('Pattern 1')
 w.snap('init')
 w.snap('ready',True)
