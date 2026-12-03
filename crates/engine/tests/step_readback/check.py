"""Check the closed, oriented shells and measure trimmed STEP faces from the file alone.

Integrate |Su x Sv| and (S-origin).(Su x Sv)/3 by Green's theorem on the
trim loops. The latter is the divergence theorem for signed solid volume.
"""
import argparse
import json
import math
import re
from collections import Counter
from pathlib import Path

from geometry import Edge, Surface, TAU, add, cross, dot, mul, norm, sub, unit, uv_speed
from part21 import File

# 12-point Gauss-Legendre, from the roots of P12 and 2/((1-x*x)*P12'(x)^2).
def quadrature():
    nodes=[]
    for i in range(1,13):
        x=math.cos(math.pi*(i-.25)/12.5)
        for _ in range(10):
            a,b=1.,x
            for j in range(2,13): a,b=b,((2*j-1)*x*b-(j-1)*a)/j
            d=12*(a-x*b)/(1-x*x)
            dx=b/d
            x-=dx
            if abs(dx)<2e-16: break
        nodes.append(((1+x)/2,1/((1-x*x)*d*d)))
    return sorted(nodes)

GAUSS=quadrature()

def intervals(a,b,breaks):
    knots=[x for x in breaks if min(a,b)<x<max(a,b)]
    knots=[a,*sorted(knots,reverse=a>b),b]
    return zip(knots,knots[1:])

def primitive(s,u,v,origin):
    if s.kind=='PLANE':
        return v,v*dot(sub(s.o,origin),s.z)/3
    area=flux=0.
    along_u=s.kind=='spline' and s.periodic_v
    if along_u:
        base=s.spline.u.lo
        breaks=s.spline.u.breaks
    elif s.kind=='spline':
        base=s.base
        breaks=s.spline.v.breaks
    elif s.kind=='CONICAL_SURFACE':
        base=-s.args[0]/math.tan(s.args[1])
        breaks=[]
    else:
        base=s.base
        breaks=[]
    for a,b in intervals(base,u if along_u else v,breaks):
        for t,w in GAUSS:
            p,du,dv=s.at(a+(b-a)*t,v) if along_u else s.at(u,a+(b-a)*t)
            n=cross(du,dv)
            area+=w*(b-a)*norm(n)
            flux+=w*(b-a)*dot(sub(p,origin),n)/3
    return area,flux

def loop_edges(db,bound,edges):
    row=db.entities[bound]
    kind,=row
    assert kind in ('FACE_OUTER_BOUND','FACE_BOUND')
    _,loop,sense=row[kind]
    result=[]
    previous=first=None
    for i in db.get(loop,'EDGE_LOOP')[1]:
        _,start,end,e,orient=db.get(i,'ORIENTED_EDGE')
        assert start==end=='*'
        edge=edges.get(e)
        if edge is None: edge=edges[e]=Edge(db,e)
        forward=orient=='.T.'
        a,b=(edge.a,edge.b) if forward else (edge.b,edge.a)
        if first is None: first=a
        else: assert a==previous, (loop,'disconnected edge loop')
        previous=b
        result.append((e,forward))
    assert result and previous==first, (loop,'open edge loop')
    if sense=='.F.': result=[(e,not forward) for e,forward in reversed(result)]
    return result

def measure_face(db,face,edges,uses,origin):
    _,bounds,surf,orientation=db.get(face,'ADVANCED_FACE')
    assert sum('FACE_OUTER_BOUND' in db.entities[b] for b in bounds)==1,(face,'outer bound')
    s=Surface(db,surf)
    sign=1 if orientation=='.T.' else -1
    loops=[loop_edges(db,b,edges) for b in bounds]
    ids=Counter()
    area=volume=0.
    for loop in loops:
        for i,fwd in loop:
            uses[i,fwd]+=1
            ids[i]+=1
            edge=edges[i]
            for t in edge.spans:
                p,_=edge.eval(t)
                u,v=s.inverse(p)
                assert norm(sub(s.at(u,v)[0],p))<=db.tol,(face,i,'edge endpoint off surface',p)
    closed_patch=all(n==2 for n in ids.values()) and len(loops)==1
    if s.kind=='SPHERICAL_SURFACE' and not closed_patch:
        # Solid angle of a spherical trim. Place the singularity of this
        # boundary integral away from the curves, including at model poles.
        directions=[unit(sub(edges[i].eval(t/8)[0],s.o)) for i in ids for t in range(9)]
        candidates=[unit((x,y,z)) for x in (-1,0,1) for y in (-1,0,1) for z in (-1,0,1) if (x,y,z)!=(0,0,0)]
        pole=max(candidates,key=lambda k:min(dot(k,h) for h in directions))
        vector_area=(0.,0.,0.)
        angle=0.
    for loop in loops:
        last_v=None
        for i,fwd in loop:
            edge=edges[i]
            knots=edge.spans if fwd else list(reversed(edge.spans))
            for a,b in zip(knots,knots[1:]):
                for t,w in GAUSS:
                    p,d=edge.eval(a+(b-a)*t)
                    u,v=s.inverse(p)
                    if s.kind=='TOROIDAL_SURFACE' and last_v is not None:
                        v+=TAU*round((last_v-v)/TAU)
                    last_v=v
                    q,du,dv=s.at(u,v)
                    error=norm(sub(q,p))
                    assert error<=db.tol,(face,i,'boundary off surface',error,db.tol)
                    if closed_patch and s.kind in ('SPHERICAL_SURFACE','TOROIDAL_SURFACE'): continue
                    if s.kind=='SPHERICAL_SURFACE':
                        radius=s.args[0]
                        h=mul(sub(p,s.o),1/radius)
                        weight=w*(b-a)
                        angle+=weight*dot(cross(pole,h),d)/(radius*(1+dot(pole,h)))
                        vector_area=add(vector_area,mul(cross(sub(p,s.o),d),weight/2))
                        continue
                    ut,vt=uv_speed(du,dv,d)
                    # Integrate across the open direction. Either branch of a
                    # periodic seam then gives the same boundary differential.
                    rate=vt if s.kind=='spline' and s.periodic_v else -ut
                    A,V=primitive(s,u,v,origin)
                    area+=w*(b-a)*rate*A
                    volume+=w*(b-a)*rate*V
    if closed_patch and s.kind=='SPHERICAL_SURFACE':
        assert len(ids)==1
        e=edges[next(iter(ids))]
        lat=[s.inverse(e.eval(t)[0])[1] for t in (0,1)]
        assert abs(abs(lat[0]-lat[1])-math.pi)<1e-8
        r=s.args[0]
        return 4*math.pi*r*r,sign*4*math.pi*r**3/3
    if s.kind=='SPHERICAL_SURFACE':
        radius=s.args[0]
        area=(sign*angle%(4*math.pi))*radius**2
        return area,(dot(sub(s.o,origin),vector_area)+sign*radius*area)/3
    if closed_patch and s.kind=='TOROIDAL_SURFACE':
        assert len(ids)==2
        windings=[]
        for i in ids:
            uv=[s.inverse(edges[i].eval(j/32)[0]) for j in range(33)]
            windings.append([round(sum(math.remainder(b[k]-a[k],TAU) for a,b in zip(uv,uv[1:]))/TAU) for k in range(2)])
        (a,b),(c,d)=windings
        assert abs(a*d-b*c)==1
        R,r=s.args
        return 4*math.pi**2*R*r,sign*2*math.pi**2*R*r*r
    assert sign*area>0,(face,s.kind,'face winding',sign,area)
    return sign*area,volume

def measure(db):
    solids=[]
    for i in db.solids:
        row=db.entities[i]
        if 'MANIFOLD_SOLID_BREP' in row:
            name,outer=row['MANIFOLD_SOLID_BREP']
            shells=[(outer,1)]
        else:
            name,outer,voids=row['BREP_WITH_VOIDS']
            shells=[(outer,1)]
            for void in voids:
                _,derived,inner,orientation=db.get(void,'ORIENTED_CLOSED_SHELL')
                assert derived=='*' and orientation=='.F.'
                shells.append((inner,-1))
        area=volume=0.
        count=0
        for shell,sense in shells:
            edges={}
            uses=Counter()
            faces=db.get(shell,'CLOSED_SHELL')[1]
            bound=db.get(faces[0],'ADVANCED_FACE')[1][0]
            first_edge=loop_edges(db,bound,edges)[0][0]
            origin=db.vertex(edges[first_edge].a)
            shell_volume=0.
            for face in faces:
                a,v=measure_face(db,face,edges,uses,origin)
                area+=a; shell_volume+=v
            assert all(uses[e,True]==uses[e,False]==1 for e in edges),(shell,'unpaired edge')
            assert shell_volume>0,(shell,'shell points inward',shell_volume)
            volume+=sense*shell_volume
            count+=len(faces)
        assert volume>0
        solids.append(dict(name=name,area=area,volume=volume,faces=count))
    assert solids
    return solids

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('file',type=Path)
    parser.add_argument('--trace',type=Path,help='compare independently integrated totals to the exact engine trace')
    parser.add_argument('--name',action='append',help='a solid the file must name; repeat once per solid, in any order')
    parser.add_argument('--product',help='the name the file must give its product')
    args=parser.parse_args()
    db=File(args.file)
    solids=measure(db)
    print(json.dumps(solids))
    if args.name is not None:
        assert sorted(s['name'] for s in solids)==sorted(args.name),('solid names',[s['name'] for s in solids],args.name)
    if args.product is not None:
        assert db.product==args.product,('product name',db.product,args.product)
    if args.trace:
        expected={}
        for line in args.trace.read_text().splitlines():
            m=re.search(r'\[solid-step\] (".*") volume=([0-9.eE+-]+) area=([0-9.eE+-]+)',line)
            if m:
                pair=expected.setdefault(json.loads(m[1]),[0.,0.])
                pair[0]+=float(m[2]); pair[1]+=float(m[3])
        assert expected and {s['name'] for s in solids}==set(expected),(solids,expected)
        for name,want in expected.items():
            for field,y in zip(('volume','area'),want):
                x=sum(s[field] for s in solids if s['name']==name)
                assert math.isclose(x,y,rel_tol=1e-6,abs_tol=0.),(name,field,x,y,(x-y)/y)

if __name__=='__main__': main()
