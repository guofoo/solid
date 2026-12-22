from math import pi,sqrt
def hand(k,o,t):
 n=2 if o=='both' else 1
 if k=='post':
  def layer(u):
   r=12-u
   h=20-u*(2-n)
   c=max(0.,1.5+(sqrt(2)-1)*u-(u if o=='lo' else 0))
   b=max(0.,r-c)
   s=max(0,c-r)
   v=pi*(r*r*(h-c)+(r**3-b**3)/3)
   a=pi*(2*r*(h-c)+sqrt(2)*(r*r-b*b)+r*r+b*b)
   return v,a,pi*((r*r if o!='hi' else 0)+(b*b if o!='lo' else 0))
 elif k=='lip':
  def layer(u):
   w,h,d=8-2*u,6-u*(2-n),4-2*u
   c=max(0,1.2+(sqrt(2)-1)*u-(u if o=='hi' else 0))
   g=min(d/2,c)
   p=w*d*g-(w+d)*g*g+4*g**3/3
   q=2*sqrt(2)*((w+d)*g-2*g*g)
   mouth=(w-2*g)*(d-2*g)
   return w*d*(h-c)+p, 2*(w+d)*(h-c)+q+w*d+mouth, (mouth if o!='hi' else 0)+(w*d if o!='lo' else 0)
 elif k=='L' and o=='side':
  def layer(u):
   w,h,b=20-2*u,40-2*u,max(0,3-2*u)
   s=w*h+b*(20+u)
   p=2*(w+h+(20+u if b else 0))
   return s*w,2*s+p*w,b*w
 else:
  def layer(u):
   if k=='turn':
    r=10-u
    a,p,h=pi*r*r,2*pi*r,24
   elif k=='L':
    w,h,b=20-2*u,40-2*u,max(0,3-2*u)
    a,p,h=w*h+20*b,2*(w+h+(20 if b else 0)),20
   else:
    w,d,h,r={'small':(20,12,24,2),'big':(128,64,96,16)}.get(k,(48,56,32,0) if o!='side' else (56,32,48,0))
    w-=2*u;d-=2*u;r=max(0,r-u)
    a=w*d-(1-pi/4)*r*r
    p=2*(w+d)-(2-pi/2)*r
    if k=='hole':
     a-=pi*(4+u)**2
     p+=2*pi*(4+u)
   h-=u*(2-n)
   return a*h,p*h+2*a,n*a
 v,a,_=layer(0)
 iv,ia,m=layer(t)
 return v-iv,a+ia-2*m,m
if __name__=='__main__':
 for l in open('sample'):
  k,o,t,x,y=l.split()
  print(k,hand(k,o,float(t)))
