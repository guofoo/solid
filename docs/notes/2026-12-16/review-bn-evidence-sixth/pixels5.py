from review import *
import struct,zlib,hashlib
def view(path):
 data=path.read_bytes()
 i=8
 chunks=[]
 while i<len(data):
  n,typ=struct.unpack('>I4s',data[i:i+8]);raw=data[i+8:i+8+n]
  if typ==b'IHDR':w,h,bits,fmt=struct.unpack('>IIBB',raw[:10]);assert (w,h,bits,fmt)==(1320,820,8,6)
  if typ==b'IDAT':chunks.append(raw)
  i+=12+n
 d=zlib.decompress(b''.join(chunks))
 prev=bytearray(w*4);out=[]
 for y in range(h):
  i=y*(w*4+1);ty=d[i]
  line=bytearray(d[i+1:i+1+w*4])
  if ty:
   for j in range(len(line)):
    a=line[j-4] if j>=4 else 0;b=prev[j];c=prev[j-4] if j>=4 else 0
    if ty==1:p=a
    if ty==2:p=b
    if ty==3:p=(a+b)//2
    if ty==4:
     x=a+b-c;da=abs(x-a);db=abs(x-b);dc=abs(x-c);p=a if da<=min(db,dc) else b if db<=dc else c
    line[j]=(line[j]+p)&255
  if 132<y<746:out.append(line[4*295:4*1030])
  prev=line
 return b''.join(out)
def checks(prefix):
 for path in sorted((D/'windows').glob(prefix+'-*-True/after.png')):
  pair=path.parent.name[:-5]
  done=D/'windows'/(pair+'-False')/'after.png'
  if not done.exists():continue
  a,b=view(done),view(path)
  original=path.parent/'original.png'
  out=[pair,'delta bytes',sum(x!=y for x,y in zip(a,b))]
  if original.exists():
   v=view(original)
   out+=['vs start',sum(x!=y for x,y in zip(a,v)),sum(x!=y for x,y in zip(b,v))]
  print(*out)
if __name__=='__main__':
 for pat in sys.argv[1:]:checks(pat)
