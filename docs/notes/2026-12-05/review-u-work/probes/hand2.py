import sys; sys.argv=['x']
exec(open('hand.py').read().split("s1 = stock")[0].replace('def fill(','def _unused(') )
exec(open('hand.py').read().split("print('fill 80/15 R3'")[1].split('\n',1)[1].split('f2 = ')[0])
s1 = stock(80, 15, 10)
def extent_small(r, d, b1):
    lo, hi = 0., pi
    for _ in range(80):
        m = (lo+hi)/2
        if in_web(d - r*cos(m), r*sin(m), d, b1): lo = m
        else: hi = m
    return 2*lo
def fill_small(d, b1, R, n=20000):
    tot = 0.; ds = (pi/2)/n
    for i in range(n):
        s_ = (i+0.5)*ds; u = R*(1-cos(s_)); du = R*sin(s_)*ds
        h = R - sqrt(max(R*R-(R-u)**2, 0.))
        tot += h*(10+u)*extent_small(10+u, d, b1)*du
    return tot
fs = fill_small(80, 15, 3)
print('small step 3 R3 hand:', s1 + pi*100*4 - pi*25*4 + fs, 'fill', fs)
for r in (16., 16.5, 17.):
    print('d100 t8 R%s union+fill hand:' % r, hull_area(100, r, 10)*8 + pi*r*r*8 + fill2(100, r, 3))
print('d100 r15 t10 large R3 lever hand:', stock(100, 15, 10) + fill2(100, 15, 3))
