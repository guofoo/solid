import sys,os,math,json,subprocess
from pathlib import Path
o=Path(os.environ["O"]);root=Path.cwd();out=o/'i3window';out.mkdir(exist_ok=True)
src=(root/'demos/lib/v034-edges-delete.py').read_text()
sys.argv=[sys.argv[0],str(root),str(out)]
exec(compile(src[:src.index("with opened('fillet-edges")],'<demo controls>','exec'))
def summary(w):
    return [l.strip() for l in w.ui().splitlines() if 'static_text' in l and any(x in l.lower() for x in ['edge','exact','volume','deleted','pick','fillet','chamfer','built on','kept','failed','saved'])]
def normal_demo():
    exec(compile(src[src.index("with opened('fillet-edges"):],'<steps 5, 6>','exec'),globals())
def all_edges():
    for key in ['fillet','chamfer']:
        data=dict(source=1,edges=[])
        data['radius' if key=='fillet' else 'size']=2.
        row=item(2,key.title()+' 1',**{key:data})
        with opened('all-'+key,(block,row)) as w:
            w.press('Iso');w.select(row['name']);w.expect('mm, volume')
            print('all '+key+' before',summary(w),flush=True)
            w.press('Edges');print('all '+key+' edit',summary(w),flush=True)
            w.click(w.at(128,-176));print('all '+key+' click',summary(w),flush=True)
            w.press('Finish');w.expect('now has');w.volume(24000-(ROUND if key=='fillet' else 80.))
            d=w.save()
            print('all '+key+' after',summary(w),d['items'][-1][key],flush=True)
def question():
    tool=item(2,'Box 2',position=(0,10,0),shape=dict(type='box',width=10.,height=10.,depth=40.))
    cut=item(3,'Cut 1',combine=dict(mode='cut',inputs=[1,2]))
    with opened('questions',(block,tool,cut)) as w:
        w.select('Box 1');w.press('Delete');print('q first',summary(w),flush=True)
        w.press('Delete');print('q twice',summary(w),flush=True)
        w.press('Fit');print('q Fit',summary(w),flush=True)
        w.click(w.at(-200,-170));print('q click',summary(w),flush=True)
        print('q rows after click', [l for l in w.ui().splitlines() if any(x in l for x in ['Delete 3','Box 1','Cut 1'])][-10:],flush=True)
arg=os.environ['I2_WINDOW']
{'demo':normal_demo,'all':all_edges,'question':question}[arg]()

