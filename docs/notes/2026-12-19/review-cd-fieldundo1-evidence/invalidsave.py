from extra import *
with window('invalidsave',FIX/'two.solid') as w:
 w.row('Box 1');w.press('Fillet');w.quiet();k='feature_pick_value';w.clickfield(k);w.replace(k,'-1');w.key('ReturnKey');w.quiet()
 print('refused',w.read(k),w.status());w.key('KeyS','logo=1');w.quiet();print('saved',w.read(k),w.status(),len(json.loads(w.doc.read_bytes())['items']))
