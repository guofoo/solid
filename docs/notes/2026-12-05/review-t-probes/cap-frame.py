from window import *
name=os.environ['REVIEW_NAME']
waitfor(lambda t:'Chamfer 2' in t,'cap root loaded')
snap(name+'-root')
print('\n'.join(l for l in ui().splitlines() if 'Chamfer 2' in l or 'Sketch 1' in l or 'building' in l.lower() or 'waiting' in l.lower()),flush=True)
if 'button "Sketch 1"' in ui():
    press('Sketch 1');press('Edit Sketch');press('Trim')
    snap(name+'-editor')
    print(rc('grab','scale=1','out='+str(out/(name+'-editor.png'))),flush=True)

