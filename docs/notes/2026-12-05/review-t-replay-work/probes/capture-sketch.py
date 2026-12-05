from window import *
name=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch 1"' in t,'open')
press('Sketch 1');press('Edit Sketch');waitfor(lambda t:'button "Finish Sketch"' in t,'editor')
snap(name+'-properties');print(rc('grab','out='+str(out/(name+'.png')),'scale=1'),flush=True)

