from window import *
n=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Box 1"' in t,'file opened')
press('Box 1');t=ui()
for i,l in enumerate(x for x in t.splitlines() if 'text_field' in x or 'static_text' in x): print(l.strip()[:120])
