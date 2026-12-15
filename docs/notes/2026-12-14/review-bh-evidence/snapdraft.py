from replay import *
def go(bld,route,late):
    name='snapdraft-'+bld+'-'+route+('-late' if late else '')
    with window(name,source=base('marked',0),tag=bld=='tag') as w:
        edit(w)
        opened(w)
        act(w,'Length 1 = 12 mm')
        w.change('12','14')
        act(w,'Path' if route.startswith("path") else 'Line')
        mouse(w,791,521,'move')
        snap(w,'cue',True)
        mouse(w,791,521)
        mouse(w,870,409)
        mouse(w,930,432)
        snap(w,'draft',True)
        act(w,'Undo')
        snap(w,'undo',True)
        if late:opened(w)
        if 'save' in route:
            s=save(w,'early')
            say('SAVED',name,len(s['curves']),s['points'][1],s['points'][8:],s['constraints'][8:])
        elif 'finish' in route:act(w,'Finish Sketch')
        elif 'back' in route:w.key('Backspace')
        elif 'numpad' in route:w.key('NumpadEnter')
        elif 'delete' in route:w.key('Delete')
        u=snap(w,'attempt',True)
        if 'Finish Sketch' in u:
            snap(w,'ready',True,opened(w))
            act(w,'Finish Sketch')
        s=save(w,'after')
        say('READ',name,len(s['curves']),s['points'][1],s['points'][8:],s['constraints'][8:])
        pick(w,'Extrude 3')
        u=wait(w.ui,lambda t:settled(t),'final build')
        snap(w,'result',True,u)
for build in ['trial','tag']:
    for route in ['path-save','path-finish','line-finish','line-back','line-numpad','line-delete']:
        for late in ([False,True] if build=='trial' and ('save' in route or 'finish' in route) else [False]):
            try:go(build,route,late)
            except Exception:traceback.print_exc()
