from replay1 import *
with window('dbg1', FIX/'angle.solid') as w:
    key=setup(w,'angle'); start=w.save('start'); shown=w.read(key)
    print(w.field('param4')['bounds'], w.field('param5')['bounds'])
    door_case(w,'angle',key,'leftBack','click',start,shown)
    print([ (f['path'].split('.')[-1], f['bounds']) for f in w.fields()])
    print(w.status())
    w.clickfield(key); w.quiet()
    print([ (f['path'].split('.')[-1], f['bounds']) for f in w.fields()][:8])
    print(w.status(), w.dump()[:12])
