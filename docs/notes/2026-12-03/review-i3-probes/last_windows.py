from window_common import *
import shutil
def receipt(w):
 return [line.strip() for line in w.rc('ui').splitlines() if re.search(r'static_text .* 11,\d+ ',line)]
def rows(ui):return re.findall(r'button "([^"]*\((?:failed|waiting[^)]*|checking)\))"',ui)
def job(w):
 ui=w.rc('ui');r=rows(ui);sts=[line.strip() for line in ui.splitlines() if re.search(r'static_text .* 11,\d+ ',line)];return (r,sts) if any('Satellite Boss (waiting' in x for x in r) and not any('checking' in x for x in r) and any('features wait for it' in x or 'failed' in x or 'waits for' in x for x in sts) else None
d=json.loads((o/'satellite-source.solid').read_text());d['items'][0]['sketch']=json.loads((o/'failure-first.solid').read_text())['items'][0]['sketch'];p=o/'direct-satellite.solid';p.write_text(json.dumps(d))
with opened(p,'direct-waits') as w:
 for visit in range(2):
  w.rc('key','c=KeyB','ctrl=1','wait=1');print('CROSS DIRECT',visit,w.until('separate boss waiting for failed external face and rebuild receipt',lambda:job(w)),flush=True)
p=o/'tray-deleted.solid'
with opened(p,'loose-tray') as w:
 w.rc('key','c=KeyB','ctrl=1','wait=1')
 def rend():
  ui=w.rc('ui');found=next((x for x in re.findall(r'button "([^"]*)"',ui) if x.startswith('Sketch 3')),None)
  if found and '(checking)' not in ui and any(s in ui for s in ['rebuilt','Rebuilt','failed','up to date','is gone','needs a face','All features']):return found,receipt(w)
 named,sts=w.until('settled sketch row after deletion',rend);print('TRAY',named,sts,flush=True);w.press(named);print('TRAY-SELECT',receipt(w),[l for l in w.rc('ui').splitlines() if 'removed' in l or 'gone' in l or 'failed' in l],flush=True)
p=o/'groove-chamfer.solid'
with opened(p,'groove-roll') as w:
 w.press('Cut 1');w.press('Roll Back');print('ROLL-BACK',receipt(w),[l.strip() for l in w.rc('ui').splitlines() if 'rolled back' in l or 'volume' in l],flush=True);w.press('Roll Forward');w.press('Chamfer 1');w.until('volume for completed chamfer',lambda:any('volume' in x and 'about' not in x for x in w.rc('ui').splitlines()));print('ROLL-FORWARD',receipt(w),[l.strip() for l in w.rc('ui').splitlines() if 'volume' in l],flush=True);w.press('Cut 1');w.press('Delete');print('DELETE',receipt(w),[l.strip() for l in w.rc('ui').splitlines() if 'what is built on' in l],flush=True)
