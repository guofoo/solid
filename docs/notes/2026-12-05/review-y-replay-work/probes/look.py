from window import *
n=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch 1"' in t,'file opened')
press('Sketch 1');press('Edit Sketch');status()
print(rc('grab','scale=1','out='+str(out/(n+'.png'))),flush=True)
snap(n+'-editor')
