import math
def pole(i):
 d=(i-63)*128/126
 return 10+(math.cos(d*math.pi/4)+1)*.5 if abs(d)<4 else 10
def section(i,t):
 a,b,c,d=[pole(j) for j in range(i-1,i+3)]
 r=((1-t)**3*a+(3*t**3-6*t*t+4)*b+(-3*t**3+3*t*t+3*t+1)*c+t**3*d)/6
 p=((-3*(1-t)**2)*a+(9*t*t-12*t)*b+(-9*t*t+6*t+3)*c+3*t*t*d)/6*126/128
 return 4*r*r,2*(1+2*p*p)/(1+p*p)
for n in [16,256,4096]:
 base,cut=51200.,256.
 for i in range(56,70):
  for j in range(n+1):
   w=128/126/(3*n)*(1 if j in [0,n] else 2 if j%2==0 else 4)
   A,B=section(i,j/n)
   base+=w*(A-400)
   cut+=w*(B-2)
 print(n,base,cut,base-cut)
for h in [10,-10,0]:
 R=20; s=2; a=math.acos(-h/R);p=math.sqrt(400-h*h)
 ball=s*math.tan(a/2); cx=math.sqrt((R-ball)**2-(h-ball)**2)
 az=R*math.asin(h/R); bz=R*math.asin((h-ball)/(R-ball))
 def figure(flat,arc):
  r=p-flat;z=R*math.sin((az-arc)/R);q=math.sqrt(400-z*z)
  return math.pi*(400*(z+20)-(z**3+8000)/3+(h-z)*(r*r+r*q+q*q)/3)
 print('sphere',h,a*180/math.pi,ball,p-cx,az-bz,figure(2,2),figure(p-cx,az-bz))
