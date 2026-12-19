from checkbar import *
for turn in range(1,5):
    width=483
    with W('recovery'+str(turn),GUIDE,width=width) as w:
        w.settled_tree()
        begin(w);w.key('KeyJ','k=down');request(w,'Sketch 3')
        snap(w,'ask');w.key('Escape');snap(w,'cancel');w.key('KeyJ','k=up')
        try:(w.run/'data'/'recovery').open('x').close()
        except FileExistsError:
            say('normal copy already made',w.save_doc()['items'][1]['extrude'])
            continue
        wait(w.bar,lambda s:'recovery copy' in s or 'working files' in s,'recovery write warning')
        snap(w,'warning');w.grab('warning');say('SAVED',w.save_doc()['items'][1]['extrude'])
        break
