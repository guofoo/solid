from bs import *
def save(width,n,src):
    guide=src==GUIDE
    tag=('next0' if guide else 'step0')+' Factory mezzanine east handrail assembly third flight drawing 2026 December revised'
    if n==204:tag+=' after site measurement'
    extra=n-len(str(R/'w'/tag/'part.solid'))
    assert extra>=0
    tag=prefix*extra+tag
    with W(tag,src,width=width) as w:
        assert len(str(w.path))==n
        w.settled_tree()
        if guide:
            w.row('Extrude 1');replace_field(w,'20','22');w.key('KeyJ','k=down')
        request(w,'Sketch 3' if guide else 'Sketch 4')
        assert 'Checking support' in w.dump('ask')
        w.rc('key','c=KeyS','logo=1','wait=0');w.rc('key','c=Escape','wait=1')
        w.dump('instant')
        if guide:w.key('KeyJ','k=up')
        w.settled_tree()
        if not guide:wait(lambda:readout(w),lambda a:a and 'updating' not in a[0],'stair readout')
        wait(w.bar,lambda b:'Saving' not in b,'end of save')
        b=w.dump('later');w.grab('later')
        height=data(w.path)['items'][1]['extrude']['height']
        same=digest(w.path)==digest(src)
        say('FILE',n,guide,b,height,same)
        assert not w.inside() and 'Edit Sketch cancelled' in b
        if b.startswith('Saved '): assert '/part.solid' in b
        assert (guide and height==22) or (not guide and same)
        return b.startswith('Saved ')
def extra_box():
    with W('visible-box',Path(os.environ['BS'])/'w/measuredhead-added/initial.solid.unchecked') as w:
        for label in ('first','second'):
            w.settled_tree();w.row('Sketch 3');w.dump(label+'-selected')
            w.press('Edit Sketch');b=w.dump(label);assert b.startswith('Pick: click an outline to edit it'),b
            w.grab(label)
            if label=='first':w.press('Finish Sketch')
        click(w,825,519);click(w,822,586);w.press('Release Reference');w.dump('release');w.press('Finish Sketch')
        s=sketch_of(w.save_doc(),'Sketch 3')
        w.row('Extrude 3');w.settled_tree()
        v=[n.get('name') for n in w.nodes() if n['role']=='static_text' and 'volume' in (n.get('name') or '')]
        say('BOX',s['points'][1],s['part_curves'],s['constraints'][-1],v)
        assert abs(s['points'][1]['at'][0]-22.5)<1e-6 and all(c[0]!=5 for c in s['part_curves']) and any('volume 3600 mm3' in value for value in v)
for n in (181,204):
    for src in (STAIR,GUIDE):
        for prefix in 'WMQPZX':
            if save(483,n,src):break
        else:raise AssertionError('Save did not arrive after Escape')
extra_box()
