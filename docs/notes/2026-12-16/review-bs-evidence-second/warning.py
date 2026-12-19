from checkbar import *
for width in (1320,483):
    with W('backup'+str(width),GUIDE,width=width) as w:
        w.settled_tree()
        (w.run/'data'/'recovery').open('x').close()
        begin(w);w.key('KeyJ','k=down');request(w,'Sketch 3')
        snap(w,'ask');w.key('Escape');snap(w,'cancel');w.key('KeyJ','k=up')
        wait(w.bar,lambda s:'recovery copy' in s or 'working files' in s,'recovery write warning')
        snap(w,'warning');w.grab('warning');say('SAVED',w.save_doc()['items'][1]['extrude'])
