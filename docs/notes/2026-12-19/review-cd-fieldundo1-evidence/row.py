from extra import *
def dump(w):
 print(w.status(),[(n['path'].split('.')[-1],n['value'],n['states']) for n in w.fields()],[(b['name'],b['path'].split('.')[-1]) for b in w.buttons() if ('copy_' in b['path'] or 'sketch_row' in b['path'])])
with window('row',FIX/'length.solid') as w:
 w.row('Sketch 1');w.press('Edit Sketch');w.quiet();w.press('Circle');w.quiet();w.click(970,397);w.click(1010,397);w.quiet();print(w.status());w.key('Escape');w.quiet();w.click(1010,397);w.quiet();dump(w)
 w.press('Sketch Row');w.quiet();dump(w);k='copy_count';w.clickfield(k);w.replace(k,'3');w.press('Apply Row');w.quiet();dump(w)
 print('sketch now',json.loads(w.save('one'))['items'][0]['sketch'].get('patterns'))
 w.click(1010,397);w.quiet();dump(w)
