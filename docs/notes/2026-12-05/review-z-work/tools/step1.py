import sys, os
sys.path.insert(0, os.path.dirname(__file__))
from cmp import compare
Z='/private/tmp/claude-501/s/283008210176/scratchpad/reviewZ'
files=[l.strip() for l in open(Z+'/oldlist-all.txt')]
def rd(p):
    try: return open(p).read()
    except FileNotFoundError: return None
stats=dict(same_as_old=0, numbers_only=0, skeleton=0, missing=0)
worst=(0,None); skel=[]; ints=[]; s2diff=[]; mainvs=[]; worst_main=(0,None); vs_main_skel=[]
moved_files=0
for f in files:
    safe=f.replace('/','__')
    old=rd(Z+'/old/'+f); h1=rd(f'{Z}/out-head/{safe}.1'); h2=rd(f'{Z}/out-head/{safe}.2'); m1=rd(f'{Z}/out-main/{safe}.1')
    if h1 is None: stats['missing']+=1; continue
    if h2 != h1: s2diff.append(f)
    # branch save against main save of the same old file
    if m1 is not None:
        c=compare(m1,h1)
        if not c['skeleton']: vs_main_skel.append((f,c['first']))
        else:
            if c['ints']: ints.append((f,c['ints'][:3]))
            if c['worst']>worst_main[0]: worst_main=(c['worst'],f,c['where'])
            if c['changed']: moved_files+=1
    c=compare(old,h1)
    if old==h1: stats['same_as_old']+=1
    elif c['skeleton']:
        stats['numbers_only']+=1
        if c['worst']>worst[0]: worst=(c['worst'],f,c['where'])
    else: stats['skeleton']+=1; skel.append((f,c['first'], m1==old))
print('files',len(files),stats)
print('worst vs old (numbers-only files):',worst)
print('worst branch-save vs main-save:',worst_main)
print('files whose numbers differ from main save:',moved_files)
print('second save differs:',s2diff)
print('integer tokens changed vs main:',ints)
print('skeleton differs branch vs main save:',len(vs_main_skel)); [print('  ',x) for x in vs_main_skel[:30]]
print('skeleton differs branch vs old (main-save==old?):',len(skel)); [print('  ',x) for x in skel[:40]]
