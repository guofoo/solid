"""Review R part 3: a row shown alone and as the input of a Fillet builds the same (ruling 7)."""
from part4 import *
from nested import term
fil=4*(1-pi/4)*40
FIL=lambda i,src: item(i,'Fillet 1',fillet=dict(source=src,radius=2.,edges=[[-40.,20.,0.]]))
base=[BLOCK(),box(2,'Pocket tool',10,8,10,(0,16,0)),item(3,'Pocket',combine=dict(mode='cut',inputs=[1,2]))]
CASES={
 'nest-pocket':(base+[H(4,3,(-20,20,0),4.,5.),lin(5,4,20,3),FIL(6,5)],'Row 5',64000-800-2*20*pi,'2 of 3'),
 'nest-legacy-1.9':([BLOCK(),H(2,1,(-20,21.9,0),4.,5.),lin(3,2,20,3),FIL(4,3)],'Row 3',64000-3*20*pi,'3 of 3'),
 'nest-cbore-edge':([BLOCK(),H(2,1,(10,20,0),3.,6.,kind='Counterbore',bore_diameter=8.,bore_depth=2.),lin(3,2,14,3),FIL(4,3)],'Row 3',64000-2*41*pi,'2 of 3'),
}
def run(tag):
    items,rowname,hand,count=CASES[tag]; p=fixture(tag,items)
    with opened(p,tag) as w:
        f=term(w,'Fillet 1'); r=term(w,rowname)
        print('NESTED',tag,'row hand',round(hand,4),'fillet hand',round(hand-fil,4),'| fillet',f[0],'| row',r[0],[b for b in w.buttons() if b.startswith(rowname)],'|',r[1],flush=True)
        saved(w)
if __name__=='__main__':
    for t in CASES: wrap(run,t)
