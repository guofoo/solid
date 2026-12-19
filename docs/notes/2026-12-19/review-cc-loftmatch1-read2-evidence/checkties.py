import math,cmath
for t in ['R30_0_45','R30_0_45.00000001','R30_0_45.0000001','R30_0_46','poly6']:
    vs=[tuple(map(float,row.split()[1:])) for row in open('branch-'+t+'.tri') if row.startswith('v ')]
    a=15 if t=='poly6' else -15-15j
    angle=30 if t=='poly6' else float(t.split('_')[-1])
    for ang in (angle,angle-(60 if t=='poly6' else 90)):
        b=a*cmath.exp(1j*math.radians(ang))
        print(t,ang,min(abs(complex(x,y)-(a+(b-a)*z/25)) for x,y,z in vs if 7<z<18))
