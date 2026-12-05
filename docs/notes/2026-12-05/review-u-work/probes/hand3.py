src = open('hand.py').read()
exec(src.split("s1 = stock")[0])
exec('def extent' + src.split('def extent')[1].split("f2 = ")[0])
print('kernel R15 union+fill:', hull_area(100, 15, 10)*8 + pi*225*8 + fill2(100, 15, 3))
print('depth-first 80/15/8 lever + fill:', stock(80, 15, 8) + fill2(80, 15, 3))
# R16.5 by a second method: Simpson in u on the raw variable with many points
def fill3(d, b, R, n=400000):
    h = R/n; tot = 0.
    for i in range(n+1):
        u = i*h; w = 1 if i in (0, n) else (4 if i % 2 else 2)
        hh = R - sqrt(max(R*R-(R-u)**2, 0.))
        tot += w*hh*(b+u)*extent(b+u, d, b)
    return tot*h/3
print('R16.5 fill2', fill2(100, 16.5, 3), 'fill3', fill3(100, 16.5, 3, 40000))
print('R16.5 union+fill (fill2):', hull_area(100, 16.5, 10)*8 + pi*16.5**2*8 + fill2(100, 16.5, 3))
