"""Prediction for an erosion by ALL normals, independent of the measured mesh."""
from planes import K,s,Q,rectangle,band
def excess(t,reverse):
    d=t*(s-1)/K   # switch from vertical to sloped
    h=t-d
    e=K*h
    # The flared increment to the cavity, compared with a sharp mitre.
    a,b=10-t,6-t
    # integrate the extra width on all four sides + four corner squares
    dv=2*(a+b)*e*h+4*e*e*h/3
    da=4*h*((a+b+e)*s-(a+b))-(rectangle(a+e,b+e)-rectangle(a,b))
    if reverse:
        # Bottom cut at z=0 clips the reach of the leaning sides. The
        # first d is straight, with half-widths x,y instead of x-f,y-f at 0.
        x,y,f=40-t,30-t,d*K
        dv+=2*(x+y)*f*d-4*f*f*d/3
        da+=4*d*((x+y)-(x+y-f)*s)-(rectangle(x,y)-rectangle(x-f,y-f))
    return dv,da
if __name__=='__main__':
    print('t','direction','switch_depth','flare_height','flare_each_side','added_air','area_change',sep='\t')
    for w in ('0.05','0.5','1','2','5'):
        t=Q(w)
        d=t*(s-1)/K
        for reverse in [False,True]:
            print(w,'out' if reverse else 'in',*(x.show(12) for x in (d,t-d,K*(t-d),*excess(t,reverse))),sep='\t')
