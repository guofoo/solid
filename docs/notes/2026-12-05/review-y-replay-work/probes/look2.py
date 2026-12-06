from window import *
n=os.environ['REVIEW_NAME']
t=waitfor(lambda t:'button "Sketch 1"' in t or 'could not open' in t.lower(),'open')
if 'could not open' in t.lower(): print([l for l in t.splitlines() if 'Could not' in l]); sys.exit(0)
press('Sketch 1');press('Edit Sketch');status()
print(rc('grab','scale=1','out='+str(out/(n+'.png'))),flush=True)
save(n+'.solid',n+'-saved')
