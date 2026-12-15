from replay import *
for mode in sys.argv[1:]:
    for target,pt in [('point',(619,527)),('line',(619,476))]:
        for late in (False,True):
            with window(mode+'-stationary-'+target+str(late),source=base('marked',0),binary=r/'baseline/target/release' if mode=='main' else None) as w:
                edit(w)
                act(w,'Line')
                def ready():
                    return wait(w.ui,lambda t:'Length 2 = 100 mm (reference)' in t and '1 closed outline, area 1200 mm2' in t,'checked support and area')
                if late:ready()
                mouse(w,*pt,'move')
                snap(w,'hover',True)
                snap(w,'answer',True,ready())
                snap(w,'final',True,wait(w.ui,lambda t:settled(t) and 'Length 2 = 100 mm (reference)' in t,'final tree'))
                mouse(w,*pt)
                snap(w,'taken',True)
                mouse(w,502,261)
                w.key('Escape');act(w,'Finish Sketch')
                sk=save(w,'saved')
                say('LAND',mode,target,late,sk['points'][8:],sk['constraints'][7:],digest(w.path))
