from window import *
name=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch 1"' in t,'sketch')
press('Sketch 1');press('Edit Sketch');press('Pick')
print(rc('grab','scale=1','out='+str(out/(name+'-pattern.png'))),flush=True)
if 'REVIEW_PICK' in os.environ:
    x,y=map(int,os.environ['REVIEW_PICK'].split(','))
    click(x,y);t=ui();(out/(name+'-selection.ui')).write_text(t)
    print('\n'.join(l for l in t.splitlines() if '#1cc ' in l or 'Edit Sketch Row' in l or 'Edit Sketch Ring' in l or 'Count' in l),flush=True)

