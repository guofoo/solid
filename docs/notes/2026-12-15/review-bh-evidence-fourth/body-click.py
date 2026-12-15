from along import *
def one(build,act_kind):
    name='inspect-'+build+'-'+act_kind
    with window(name,source=base('marked',0),binary=r/'main/target/release' if build=='main' else None) as w:
        w.settle()
        act(w,'Top');act(w,'Fit')
        timed(w,708,410,40.)
        snap(w,'first')
        if act_kind=='far':timed(w,420,183,40.1)
        if act_kind=='another':timed(w,770,23,40.1)
        timed(w,708,410,40.5 if act_kind=='half' else 40.3)
        t=snap(w,'pair',True)
        say('INSPECT',build,act_kind,status(t))
        if act_kind=='third':timed(w,708,410,40.4);snap(w,'third',True)
        w.key('Escape')
        save(w,'disk')
        say('RESULT',name,digest(w.path))
for bld in sys.argv[1:]:
    for kind in ('third','far','half','another'):
        try:one(bld,kind)
        except Exception:traceback.print_exc()
