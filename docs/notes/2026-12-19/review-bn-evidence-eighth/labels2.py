from matrix import *
import zlib,struct
def region(path,x,y,ww,hh):
 # Read a rectangle of remote grab pixels for visual inspection.
 raw=path.read_bytes();dat=b'';i=8
 width,h=struct.unpack('>II',raw[16:24])
 assert raw[25]==6
 while i<len(raw):
  n=int.from_bytes(raw[i:i+4],'big')
  if raw[i+4:i+8]==b'IDAT':dat+=raw[i+8:i+8+n]
  i+=n+12
 data=zlib.decompress(dat);stride=4*width+1
 mask=int.from_bytes(b'\xff\0'*(2*ww),'little');a=b=0;out=[]
 for j in range(y+hh):
  o=j*stride;f=data[o];o+=1+4*x
  t=int.from_bytes(data[o:o+4*ww],'little')
  if f==0:a=b=0
  else:assert f==2,(f,path)
  a=(a+(t&mask))&mask;b=(b+((t>>8)&mask))&mask
  if j>=y:out.append((a|(b<<8)).to_bytes(4*ww,'little'))
 return out
def savepng(path,rows):
 def block(k,s):return struct.pack('>I',len(s))+k+s+struct.pack('>I',zlib.crc32(k+s))
 path.write_bytes(b'\x89PNG\r\n\x1a\n'+block(b'IHDR',struct.pack('>IIBBBBB',len(rows[0])//4,len(rows),8,6,0,0,0))+block(b'IDAT',zlib.compress(b''.join(b'\0'+r for r in rows)))+block(b'IEND',b''))
def order():
 for f in ['plain','face']:
  for k in list(spec)[:12]:
   for r in 'TPD':
    if k!='across' or r!='P':yield f,k,r
def sheet(mode,stage,tag):
 rows=[];coord=[]
 for f,k,r in order():
  name=mode+'-'+f+'-'+k+'-'+r
  scale=3.29
  if stock(f,k):scale=329/math.tan(math.radians(16))/(.54*math.sqrt(7300 if k=='rim' else 20900)/math.sin(math.radians(16))-5)
  u,v=spec[k][1]
  if k=='edge' and mode not in ['grid-reject','grid-plain','frames-escape','grid-escape']:v=34
  x=round(650+scale*u);y=round(450-scale*v);coord.append((name,x,y))
  path=D/'windows'/name/(stage+'.png')
  piece=region(path,x-70,y-30,140,60) if path.is_file() else [b'\xdd\xdd\xdd\xff'*140]*60
  rows.append(piece)
 savepng(D/(tag+'.png'),[b''.join(row[j] for row in rows[i:i+7]) for i in range(0,len(rows),7) for j in range(60)])
 (D/(tag+'.txt')).write_text('\n'.join(str(x) for x in coord))
if __name__=='__main__':sheet(*sys.argv[1:])
