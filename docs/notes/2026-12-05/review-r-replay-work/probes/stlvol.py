import struct, sys
def vol(p):
    b=open(p,'rb').read()
    if b[:5]==b'solid' and b'facet' in b[:300]:
        import re; v=[tuple(map(float,m)) for m in re.findall(rb'vertex\s+(\S+)\s+(\S+)\s+(\S+)',b)]; tris=[v[i:i+3] for i in range(0,len(v),3)]
    else:
        n=struct.unpack('<I',b[80:84])[0]; tris=[]
        for i in range(n):
            o=84+50*i; f=struct.unpack('<12f',b[o:o+48]); tris.append((f[3:6],f[6:9],f[9:12]))
    s=0
    for a,b_,c in tris:
        s+=a[0]*(b_[1]*c[2]-b_[2]*c[1])-a[1]*(b_[0]*c[2]-b_[2]*c[0])+a[2]*(b_[0]*c[1]-b_[1]*c[0])
    return s/6,len(tris)
for p in sys.argv[1:]: print(p.split('/')[-1],*vol(p))
