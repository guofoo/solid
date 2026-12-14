exec((__import__('pathlib').Path(__file__).parent/'base.py').read_text())
for p in ['old','new']:
 f=make(p,'typed',five)
 if f:print('SAME AS MY FILE',f.read_bytes()==parts['tab500'].read_bytes())
 for name in ('tab500','tab15','notch6','neck'):check(p,name,parts[name])
 for name in ('f1c','thin'):
  with ArcWindow(p,'press-'+name,parts[name]) as v:
   v.edit();v.press('Finish Sketch');look(v,'closed',True)
   v.press('Extrude');t=look(v,'pressed')
   if 'button "Extrude 1"' in t:prop(v)
   save(v);f=v.path
  if p=='old':
   for q in ('old','new'):check(q,'reread-'+name,f)
