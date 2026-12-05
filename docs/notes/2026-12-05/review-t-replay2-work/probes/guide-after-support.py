from window import *
name=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch 1"' in t,'sketch in tree')
press('Sketch 1');press('Edit Sketch')
waitfor(lambda t:'button "Finish Sketch"' in t,'sketch editing')
waitfor(lambda t:'Checking support edges' not in t and 'checking exact geometry' not in t.lower(),'support results on the face');press('Trim');snap(name+'-editor')
print(rc('grab','scale=1','out='+str(out/(name+'-editor.png'))),flush=True)
if 'REVIEW_CLICKS' in os.environ:
    for index,pair in enumerate(os.environ['REVIEW_CLICKS'].split()):
        x,y=map(int,pair.split(','));click(x,y);status();snap(name+f'-click{index}')
    save(name+'.solid',name+'-saved')

