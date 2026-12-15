from window import *
for act in ['Box 1','Chamfer','Save','rename']:
    with window('during-'+act,parts/'branch.solid') as w:
        branch(w,interrupt=act)
        if act=='Save':
            w.wait('Saved')
            w.snap('saved')
