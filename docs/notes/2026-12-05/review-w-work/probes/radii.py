from parts import *
T=json.loads((out/'truth.json').read_text())
for r in [1,1.5,2,2.5,2.75,3.1,3.2,3.25,3.3,3.5,4,4.5,5,5.5]:
 a=5200+2*pi*r*(20-r)
 save('million-radius-'+str(r),[box(1,40,20,30,pos=(1e6,0,0)),cyl(2,r,60,pos=(1e6+5,0,0)),comb(3,1,2)],24000-pi*r*r*20,'40×20×30 at X=1e6 minus an axial bore R='+str(r),a)
T.update(rows);(out/'truth.json').write_text(json.dumps(T,indent=2))
