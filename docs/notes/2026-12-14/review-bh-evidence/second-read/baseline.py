from support import *
with window('main-failure',source=fixture('failed'),binary=r/'baseline/target/release') as w:
    tree(w,'initial')
    edit(w)
    snap(w,'done',True,wait(w.ui,lambda x:'Sketch 3 waits for Cut 1' in x and 'Length 2 = 45 mm' in x,'failed check'))
    act(w,'Dimension');mouse(w,619,526);snap(w,'corner')
    mouse(w,650,300)
    snap(w,'after',True)
    sk=store(w,'saved')
    say('FAILED-EDIT',sk['constraints'][-1])
