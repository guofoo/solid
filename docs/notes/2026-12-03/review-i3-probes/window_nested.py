from window_common import *
import shutil
for end in ['false','true']:
 source=o/f'nested-end-{end}.solid';name=o/f'nested-ui-{end}.solid';shutil.copyfile(source,name)
 with opened(name,'nested-'+end) as w:
  w.press('Cut 1');w.press('Delete');msg=[l.strip() for l in w.rc('ui','find','role=static_text').splitlines() if re.search(r' 11,\d+ ',l)]
  tree=w.rc('ui','find','role=button');print('DELETE',end,msg,'asked',bool(re.search(r'button "Delete \d+',tree)),flush=True)
  js=json.loads(w.save());print('SAVED',end,[i['name'] for i in js['items']],flush=True);w.press('Undo');w.save();print('UNDO',end,name.read_bytes()==source.read_bytes(),flush=True)
