from design import *
from skew import show
def at(top,label):
    m=re.search(r'#([0-9a-f]+) static_text "'+label+r'" (\d+),(\d+)',top);assert m,label
    return next(i for i,(node,_) in enumerate(fields(top)) if re.search('#'+node+r' text_field[^\n]* \d+,'+m[3]+r' ',top))
def run(ex,precision=False):
    t='draft-exit-'+ex;g=base()+[pattern()];g[2]['pattern']['spacing']=12.3456789012;p=fixture(t,g)
    with opened(p,t) as w:
        print('START',ex,show(w,'Linear Pattern 1'),fields(w.ui())[:5]);idx=3;orig=w.save();typ(w,idx,'5');print('TYPED',ex,fields(w.ui())[:5],w.title())
        if ex=='button-save':d=w.save()
        elif ex=='key-save':
            w.key('KeyS','logo=1');print('SAVEKEY',w.status(),w.title());w.until('saved current document',lambda:'Saved' in (w.status() or ''));d=json.loads(p.read_text())
        elif ex=='tab-save':w.key('Tab');d=w.save()
        elif ex=='click-save':
            # physically click the Save toolbar button, which can entail a real blur
            m=re.search(r'button "Save" focusable(?:,focused)? (\d+),(\d+) (\d+)x(\d+)',w.ui());x,y,ww,hh=map(int,m.groups());w.click(x+ww//2,y+hh//2)
            w.until('physically saved',lambda:'Saved' in (w.status() or ''));d=json.loads(p.read_text())
        elif ex=='another-row':row(w,'Hole 1');d=w.save()
        elif ex=='return':w.key('ReturnKey');d=w.save()
        elif ex=='escape':w.key('Escape');d=w.save()
        print('RESULT',ex,d['items'][-1]['pattern'],w.title(),fields(w.ui())[:5],w.status())
    with opened(p,t+'-again') as w:
        print('AGAIN',ex,show(w,'Linear Pattern 1'),fields(w.ui())[:5])
if __name__=='__main__':
    for ex in ('return','tab-save','another-row','click-save','button-save','key-save','escape'):wrap(run,ex)

