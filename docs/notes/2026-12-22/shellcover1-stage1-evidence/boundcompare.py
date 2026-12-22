from analyse import *
def readbounds():
 bb={}
 for line in Path('bounds.log').read_text().splitlines():
  r=line.split('\t')
  if len(r)>=6:bb[tuple(r[:5])]=r[5:]
 return bb
if __name__=='__main__':
 from comparisons import diff
 diff(readbounds(),load("localbounds"),"localbounds")
