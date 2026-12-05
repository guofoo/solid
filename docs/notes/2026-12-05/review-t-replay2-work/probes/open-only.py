from window import *
n=os.environ['REVIEW_NAME']
t=waitfor(lambda t: 'button "Sketch 1"' in t or any(x in t.lower() for x in ['could not open','damaged','cannot open','conflict']), 'read or refusal')
snap(n+'-open');status()
print('\n'.join(x for x in t.splitlines() if any(y in x.lower() for y in ['damage','no longer','could not','held','conflict','cannot'])),flush=True)
if os.getenv('REVIEW_SAVE'):save(n+'.solid',n+'-saved')
