from pathlib import Path
r=Path(__file__).parent
s=(r/'tab.py').read_text().rsplit('if __name__',1)[0]
s=s.replace("r.parent/'blank.solid'",'None').replace("v.edit();v.press('Line')","v.press('Sketch Front');v.press('Line')")
exec(s)
five=['10 0','2 90','5 0','0.0000000005 90','5 180','2.9999999995 90','10 180','5 270']
neck=['20 0','10 90','10 0','10 270','20 0','20 90','20 180','9.999999998 270','10 180','9.999999998 90','20 180','20 270']
for k,steps in [('fromblank5',five),('fromblank8',neck)]:
 path=make('old',k,steps)
 if path:
  for p in ['old','new']:cross(p,'reopen-'+k,path)
  cross('old','again-'+k,r/'windows'/('new-reopen-'+k)/('reopen-'+k+'.solid'))
 make('new',k,steps)
