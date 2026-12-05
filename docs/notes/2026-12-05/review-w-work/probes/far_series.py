from parts import *
T=json.loads((out/'truth.json').read_text())
for label,x,dx in [('1000',1000,0),('100000',100000,0),('1000000-plus',1e6,6e-7),('minus-million',-1e6,6e-7),('million-fraction',1e6+.25,6e-7),('10000000',1e7,6e-7),('size-twin',0,6e-7)]:
 w=40+dx;h=20;depth=30;r=3
 ar=2*(w*h+h*depth+depth*w)-2*pi*r*r+2*pi*r*h
 save('translate-case-'+label,[box(1,w,h,depth,pos=(x,0,0)),cyl(2,r,60,pos=(x+5,0,0)),comb(3,1,2)],w*h*depth-pi*r*r*h,'translated rectangular stock minus a transverse round bore',ar)
T.update(rows);(out/'truth.json').write_text(json.dumps(T,indent=2))
