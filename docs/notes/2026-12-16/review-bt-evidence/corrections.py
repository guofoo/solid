from fieldsBT import *
def created(kind):
 src=BOX
 if kind=='cylinder':
  d=json.loads(TURN.read_bytes());d['items']=[i for i in d['items'] if i['id'] in [3,4]];src=R/'rad.solid';src.write_text(json.dumps(d))
 with window('new'+kind,src) as w:
  w.press('Linear Pattern' if kind=='cylinder' else 'Circular Pattern')
  w.row('Hole 1' if kind=='cylinder' else 'Box 1')
  w.snap('form');w.type_field('feature_pick_value','4.123456789' if kind=='cylinder' else '120.123456789');w.quiet()
  w.type_field('feature_pick_count','3');w.quiet()
  if kind!='cylinder':w.press('Y axis')
  w.snap('created');w.save('created')
  if kind!='cylinder':
   probe(w,'param4',set5('1rad'));probe(w,'param1',set5())
if __name__=='__main__':batch([(created,('sweep',)),(created,('cylinder',))])
