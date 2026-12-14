import math
q=(4-math.pi)/4
print('Loft',20*(400+4*225+100)/6,'area',10*math.hypot(20,5)+2*5*math.hypot(20,5)/2,'boss',4*4*3,'drill',(-5+2,-5+3))
print('Fillet',20*q,'Chamfer',20*1*1/2,'split',2000-2*3*5-4*q,'whole',2000-2*6*5-10*q)
print('cap',2000-20*math.pi,'side',2000-20*q)
for x in (True,False):
 a,b,h=(100,4,20) if x else (2,2,20)
 c,d=(2,2) if x else (100,4)
 print(a,b,(a+c)/2*math.hypot(h,(b-d)/2),(b+d)/2*math.hypot(h,(a-c)/2))
