from math import *
def integrate(f,a,b,n):
 h=(b-a)/n
 return h/3*(f(a)+f(b)+sum((4 if i%2 else 2)*f(a+i*h) for i in range(1,n)))
def chord(t):
 z,w=sin(t),cos(t)
 return integrate(lambda u:sqrt((20+sqrt(16-z*z))**2-(20-w*u)**2)*w*w,-1,1,128)
b=integrate(chord,-pi/2,pi/2,512)
print('sweep',160*pi*pi,b,160*pi*pi-b,'loft',20*((16*pi+144)/3+64*sqrt(2)/pi)-20*pi)
V=40/3*818;theta=pi/2-atan(3.5/40);A=4*(tan(theta/2)-theta/2)
print('ends',theta,A,V-16*A,V-16*A-10895.396299578013,V-.5*16*sin(theta))
print('inner radius projected at rim',8+7/40*(40-2-2/3)-2*hypot(1,.175))
print('offset',2*.175+2*hypot(1,.175))
print('flat delta',5012.09469170350-5012.094281494563,40096.757533628-40096.7561378112)
print('change',10888.945189900345-10891.781651016388,10886.934548684481-10886.333165793623,10876.037599846322-10875.444088659111)
print('tangent',10873.375437804027-250*pi,86986.99988223778-2000*pi)
