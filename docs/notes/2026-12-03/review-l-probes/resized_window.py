from window_common import *
import shutil
base=o/'widened-filleted.solid';dest=o/'permanent-edge.solid';shutil.copy2(base,dest)
def status(ui):return [x.strip() for x in ui.splitlines() if '11,969' in x or 'Take Away Lost' in x or '1 lost' in x or 'volume' in x]
def present(w,description,fn):
 return w.until(description,lambda:(lambda u:u if fn(u) else None)(w.rc('ui')))
with opened(base,'two-named-exact') as w:
 w.press('Fillet 1');u=present(w,'two-edge exact volume',lambda u:'35982.832' in u);print('BEFORE',status(u),flush=True)
os.environ['SOLID_ENGINE']='mesh'
with opened(dest,'two-named-preview') as w:
 u=present(w,'fillet row available',lambda u:re.search(r'button "Fillet 1[^"]*"',u));row=re.search(r'button "(Fillet 1[^"]*)"',u)[1];print('ROW',row,flush=True);w.press(row);w.press('Edges')
 u=present(w,'stored slots enumerated on preview',lambda u:'1 lost' in u or 'Click an edge' in u or 'stays as saved until' in u);print('PREVIEW',status(u),flush=True)
 if 'button "Take Away Lost"' in u:
  w.press('Take Away Lost');w.press('Finish');u=present(w,'committed edit or workers refusal',lambda u:'button "Cancel Edges"' not in u or 'failed' in u or 'cannot' in u);print('COMMIT',status(u),flush=True);j=json.loads(w.save());print('SAVED',[(i['name'],i.get('fillet'),i.get('pick_names')) for i in j['items'] if 'fillet' in i],flush=True)
del os.environ['SOLID_ENGINE']
with opened(dest,'one-named-exact') as w:
 w.press('Fillet 1');u=present(w,'exact volume after reopening',lambda u:('35987.124' in u or '35982.832' in u) and 'checking exact geometry' not in u);print('REOPEN',status(u),flush=True)
