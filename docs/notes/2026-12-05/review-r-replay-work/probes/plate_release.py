from meet import *
from math import sqrt
t='plate-observed'
p=WORK/'plate.solid'
with opened(p,t) as w:
    w.settled();w.pressp('Sketch 4');w.press('Edit Sketch');w.press('Pick')
    path=WORK/(t+'.png');w.rc('grab',f'out={path}')
    width,height,bpp,rows=png_pixels(path);print('FRAME',width,height)
    # Locate the two green circles in this frame, then pick a diagonal point well clear of both axes.
    for left in (True,False):
        pts=[]
        for y in range(int(240*height/820),int(640*height/820)):
            for x in range(int((260 if left else 690)*width/1320),int((620 if left else 1040)*width/1320)):
                r,g,b=rows[y][x*bpp:x*bpp+3]
                if g>75 and g>r+55 and b>r+30 and g>b:pts.append((x,y))
        if not pts: raise ValueError('no green circle detected')
        xy=[[a[k] for a in pts] for k in (0,1)];bounds=[(min(v),max(v)) for v in xy];print('BOUNDS',bounds)
        cx,cy=[sum(v)/2 for v in bounds];r=(bounds[0][1]-bounds[0][0])/2
        for dx,dy in ((.707,-.707),(-.707,-.707),(0,-1),(0,1)):
            x=round((cx+dx*r)*1320/width);y=round((cy+dy*r)*820/height)
            w.click(x,y);print('PICK',x,y,w.status())
            if re.search(r'Circle|curve|projection|arc',w.status() or '',re.I):
                w.press('Release Reference');print('RELEASE',w.status());break
    w.press('Finish Sketch');w.settled();w.pressp('Hole 1');print('HOLE',w.exact());w.pressp('Fillet 1');print('FILLET',w.exact());print('ROWS',w.buttons()[-18:]);print('SAVED',names(w))

