from moreBT import *
def sized(main,short,suffix):
 d=json.loads(BOX.read_bytes());d['items'][0]['position']=[100,0,0];source='Front axle mounting plate on the right hand side of the bracket supporting the upper bearings and the cover of the main housing under the outer casing'+suffix
 d['items'][0]['name']=source
 dest=R/'barsbase.solid';dest.write_text(json.dumps(d))
 with window('closebar'+str(short)+str(len(suffix)),dest,1320,main)as w:
  w.press('Circular Pattern');w.row(source)
  w.type_field('feature_pick_value','359.9999996'if short else '360');w.quiet();w.type_field('feature_pick_count','3');w.quiet();w.press('Y axis')
  r.until(lambda:('48000 mm3'if short else '72000 mm3')in str(w.nodes()),'volume after pattern')
  w.snap('created')
  seen=set()
  for width in [517] if suffix else [483]:
   w.resize(width);w.quiet();s=w.status()
   if s not in seen:
    seen.add(s);w.snap(str(width));w.frame(str(width))
   print('CUT',main,short,width,s,flush=True)
   if 'degrees' in s and '…' not in s:break
  print('SIZE',main,short,json.loads(w.save('made'))['items'][-1].get('pattern'))
if __name__=='__main__':batch([(sized,(m,s,suffix))for suffix in [' of the truck','']for s in [True,False]for m in [False,True]])
