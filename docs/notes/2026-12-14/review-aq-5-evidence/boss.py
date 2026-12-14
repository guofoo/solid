exec((__import__('pathlib').Path(__file__).parent/'shown.py').read_text().split('def one(')[0])
for k in sys.argv[1:]:
 for p in ('old','new'):
  try:
   f=r/'windows'/'old-follow-directed-30.000000001'/'follow-directed-30.000000001.solid' if k=='direct' else file('ref2') if k=='linkpt' else oldfile(k) if k!='tab500' else parts[k]
   with ArcWindow(p,'boss-'+k,f) as v:
    t=ready(v)
    if k=='direct':
     t=steps(v,['Front','Fit',newpick(t,'Sketch 1'),'Edit Sketch','Pick',('snap','face'),('pix',969 if p=='old' else 1044,480),'Release Reference',fin])
    elif k=='linkpt':
     t=steps(v,['Box 1',('field',1,'50'),'Front','Fit','Sketch 1','Edit Sketch','Pick',('pix',446,518),'Release Reference',fin])
    elif k=='tab500':
     t=steps(v,['Sketch 1','Edit Sketch','Length 4 = 0 mm',('field',2,'1'),fin])
    else:
     t=steps(v,['Sketch 1','Edit Sketch',fin]);print('PROMISE',k,p,bar(t),note(t))
     t=step(v,ex,'press')
    print('EXTRA',k,p,bar(t),treerows(t),flush=True)
    result(v,'Extrude 1' if k=='tab500' else 'Union 1');save(v)
  except (AssertionError,IndexError) as e:print('STOP',k,p,str(e)[:150],flush=True)
