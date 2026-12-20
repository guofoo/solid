from math import pi,sqrt
def plate(t):
 h=10-t;r=3+t;f=5-t;w=100-2*t;d=60-2*t
 section=w*d-3*(1-pi/4)*f*f-2*pi*r*r
 perimeter=2*(w+d)-3*(2-pi/2)*f+4*pi*r
 R=12-t;top=30-t
 end=40.5-t*sqrt(2)-R
 cap=R-(top-end)
 fillet=(225+2*r*r/3)*r-30*pi*r*r/4
 vol=h*section+pi*(fillet+(end-13)*R*R+(top-end)*(R*R+R*cap+cap*cap)/3)
 area=h*perimeter+section-225*pi+2*pi*r*(15*pi/2-r)+2*pi*R*(end-13)+pi*(cap+R)*sqrt(2)*(top-end)+pi*cap*cap
 return vol,area,section
v,a,s=plate(0);u,b,q=plate(2)
history=(v-u,a+b+s-q)
suppressed=(v+10*(16000-6000)-pi*25*30,a+10000+(2*120)*10+s+10000+pi*10*30-2*pi*25)
if __name__=='__main__':
 print(history,suppressed)
 dz=2*sqrt(2)-2.5
 print('straight cylinder',history[0]-pi*dz**2*(10-dz/3),history[1]+pi*dz*(20-(20-dz)*(sqrt(2)-1)))
