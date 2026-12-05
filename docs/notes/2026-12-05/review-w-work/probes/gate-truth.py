from parts import *
def lens(R,r,d):
 if d>=R+r:return 0.
 if d<=abs(R-r):return pi*min(R,r)**2
 x=(d*d+R*R-r*r)/(2*d)
 def cap(r,x):
  h=sqrt(max(0,(r-x)*(r+x)))
  return r*r*atan2(h,x)-x*h
 return cap(R,x)+cap(r,d-x)
def knob(n):
 # y in 20..24 uses y−20=4 sin(t), outer radius 16+4 cos(t).
 flutes=12*(14*lens(20,3,20)+simpson(lambda t:4*cos(t)*lens(16+4*cos(t),3,20),0,acos(.25),n))
 disc=pi*9-(9*acos(2.5/3)-2.5*sqrt(9-6.25))
 fillet=pi*simpson(lambda t:(16+4*cos(t))**2*4*cos(t),0,pi/2,n)
 base=pi*(12.5**2*6+20**2*14)+fillet-14*disc-flutes
 return base,base-(chord(12.5,1.65)-chord(3,1.65))/2
def cap(n):
 # Shoulder is a concave fillet. At radial distance 22−2 sin(t) added height =2(1−cos(t)).
 f=simpson(lambda t:2*pi*(22-2*sin(t))*2*(1-cos(t))*2*cos(t),0,pi/2,n)
 v=pi*(50**2*8+20**2*30-15**2*15-2*(26.5**2-23.5**2)-4*(3.3**2*1.2+5.5**2*6.8))
 return v+f-pi*(20-1/3)-pi*(50-1/3)-chord(20,2)/2
def pillow(n):
 # Cross section extruded in z. Two ribs each cover 8 of fillet's 50 mm length.
 v=50*(160*12+60*33+pi*30**2/2-pi*17.5**2)
 v+=2*((1-pi/4)*9*(50-8)+20*20/2*8)
 # Through All starts at the top of the base and cuts downward, away from the ribs.
 v-=2*12*(110+pi*5.5**2)
 v-=(chord(30,3)-chord(17.5,3))/2
 v-=2*pi*(17.5+1/3)
 return v
for n in [256,1024,4096,16384]:print(n,'knob, knob-hole',knob(n),'cap',cap(n),'pillow',pillow(n))
