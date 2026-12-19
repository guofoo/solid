from checkbar import *
def demo(label,width,src,main=False):
    base=' Factory mezzanine east handrail assembly third flight drawing 2026 December revised'
    tag=label+base
    with W(tag,src,width=width,binary=R.parent/'main/target/release' if main else B) as w:
        if src==GUIDE:
            begin(w);w.key('KeyJ','k=down')
        else:w.settled_tree()
        request(w,'Sketch 4' if src==STAIR else 'Sketch 3')
        snap(w,'ask')
        w.rc('key','c=KeyS','logo=1','wait=0');w.rc('key','c=Escape','wait=1')
        snap(w,'esc')
        if src==GUIDE:w.key('KeyJ','k=up')
        w.settled_tree()
        if src==STAIR:wait(lambda:readout(w),lambda a:a and 'updating' not in a[0],'stair readout')
        wait(w.bar,lambda b:'Saving' not in b,'end of save')
        snap(w,'later');w.grab('later')
        say('DISK',len(str(w.path)),data(w.path)['items'][1]['extrude'],digest(w.path)==digest(src))
for label,width,src,main in [('base0',483,GUIDE,True),('step0',483,STAIR,False)]:
    try:demo(label,width,src,main)
    except Exception:traceback.print_exc()
