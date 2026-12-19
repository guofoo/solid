from checkbar import *
def extra(tag,what,width):
    with W(tag,GUIDE,width=width) as w:
        begin(w)
        if what=='redo':w.press('Undo');w.settled_tree()
        w.key('KeyJ','k=down');request(w,'Sketch 3');snap(w,'wait')
        if what=='hover':
            w.press('Fillet');snap(w,'tool');w.key('KeyJ','k=up');w.settled_tree();snap(w,'steady');w.grab('steady')
            x=width//2-10
            for y in [486,500,515,536,550,565,580,470,455,440,425,410,395]:
                w.mouse('move',x,y)
                if 'Under the pointer' in snap(w,'y'+str(y)):
                    w.grab('over');break
            w.mouse('move',150,185);snap(w,'off')
        elif what=='path':
            w.rc('key','c=KeyS','logo=1','wait=0');w.rc('key','c=Escape','wait=1')
            snap(w,'instant');w.key('KeyJ','k=up');w.settled_tree();wait(w.bar,lambda b:'Saving' not in b,'save done')
            b=snap(w,'end');w.grab('end');say('FILE',len(str(w.path)),data(w.path)['items'][1]['extrude'])
            return 'Saved ' in b
        elif what=='hold':
            w.key('Escape');snap(w,'end');w.key('KeyJ','k=up');w.settled_tree()
            w.key('KeyK');snap(w,'plain_key')
        elif what=='redo':
            w.key('Escape');snap(w,'end');w.key('KeyJ','k=up');w.settled_tree()
            w.key('KeyZ','logo=1','shift=1');snap(w,'redo');w.settled_tree();snap(w,'late')
            say('height',w.save_doc()['items'][1]['extrude'])
        elif what=='early':
            w.key('Escape');snap(w,'end');w.key('KeyK');snap(w,'next');w.key('KeyJ','k=up')
            w.settled_tree();snap(w,'late')
        elif what=='again':
            w.key('Escape');snap(w,'end');w.press('Edit Sketch');snap(w,'next')
            w.key('Escape');snap(w,'second');w.key('KeyJ','k=up');w.settled_tree();snap(w,'late')
        elif what=='section':
            w.press('Section');snap(w,'toggle');w.key('Escape');snap(w,'end');w.key('KeyJ','k=up')
            w.settled_tree();snap(w,'late');w.grab('section')
        return True
for what in sys.argv[2:]:
    try:
        if what=='path':
            for note in ['Factory mezzanine east handrail assembly third flight drawing 2026 December revised after site measurement','Factory mezzanine east handrail assembly third flight drawing 2026 December revised','Factory mezzanine east handrail assembly third flight drawing']:
                for i in range(6):
                    if extra(sys.argv[1]+str(i)+' '+note,what,483):break
        elif what.isdigit():extra(sys.argv[1]+what,'hover',int(what))
        else:extra(sys.argv[1]+what,what,1320)
    except Exception:traceback.print_exc()
