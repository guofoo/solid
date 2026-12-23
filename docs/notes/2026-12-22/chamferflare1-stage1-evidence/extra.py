from pathlib import Path
p=Path(__file__).parent
def replace(file,x,y):
 f=p/file;t=f.read_text();assert x in t;f.write_text(t.replace(x,y))
replace('probe.rs','pts.push(line([x,30.]));','if !pre.starts_with("mini"){pts.push(line([x,30.]));}')
replace('probe.rs','pts.push(line([-y,30.]));','if !pre.starts_with("mini"){pts.push(line([-y,30.]));}')
replace('probe.rs','"small"=>hole','"miniHole"=>hole(stock,7.,0.5),\n "small"=>hole')
replace('probe.rs','"cut"=>Solid', '''"cylinder"=>{
 pos=[a,0.,(400.-a*a).sqrt()];
 Solid::Boolean{mode:BoolMode::Difference,a:Solid::Cylinder{radius:20.,top_radius:20.,height:40.}.into(),tools:vec![block([a+20.,0.,0.],[40.,60.,60.])]}}
 "cut"=>Solid''')
replace('cases.py',' if pre==\'cut\':', ''' if pre.startswith('mini'):
  vol-=20*W*h;area-=40*(W+h)
  if pre=='miniHole':vol-=pi*h/4;area+=pi*(h-.5)
 if pre=='cut':''')
replace('cases.py','with open(p/\'cases\'','''for op in ['C','F']:
 for pre in ['mini','miniHole']:
  for s in [1,1.1,1.25,1.5,1.75,2,2.5,2.9]:add(op,pre,.5,h=3,s=s,mode='detail' if s==2 else 'normal')
 for x in [-10,0,5,10]:
  for s in [1,4,8]:
   if op=='F' and x<0 and s>=5:continue
   z=sqrt(400-x*x);q=pi/2+asin(x/20);base=400*q+x*z
   skin=2*base+40*(40*q+2*z)
   if op=='C':
    t=s/20;dx=x*(1-cos(t))+z*sin(t);dz=z*(1-cos(t))-x*sin(t)
    U=(s*dx+400*(t-sin(t)))/2
    shorten=2*s-hypot(dx,dz-s)
   else:
    # integrate zcircle-zfillet from cylinder contact to x
    X=x-s;Z=sqrt((20-s)**2-X*X);xt=20*X/(20-s)
    def primitive(r,v):return (v*sqrt(max(0,r*r-v*v))+r*r*asin(v/r))/2
    U=primitive(20,x)-primitive(20,xt)-Z*(x-xt)-primitive(s,s)+primitive(s,xt-X)
    shorten=z-Z+20*(asin(x/20)-asin(xt/20))-s*(pi/2-asin(X/(20-s)))
   cases[f'{op}-cyl-{x}-s{s}']=[op,'cylinder',40,x,0,40,s,'normal','-','-',40*base,skin,40*U,40*(base-U),skin-2*U-40*shorten,'-']
with open(p/'cases\'''')
