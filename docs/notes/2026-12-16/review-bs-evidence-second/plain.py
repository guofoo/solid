from stock import *
def simple(version,what,tag):
    src=stock_doc('other') if what in ('added','hidden') else STAIR if what=='stair' else GUIDE
    name='Sketch 4' if what=='stair' else 'Sketch 3'
    if what=='hidden':src['items'][-1]['visible']=False
    binary=R/version/'target/release' if version in ('head','old') else R.parent/'main/target/release' if version=='main' else B
    with W(tag+version+'-'+what,src,binary=binary) as w:
        shutil.copyfile(w.path,w.run/'initial.solid')
        w.settled_tree();w.row(name);snap(w,'selected');traced(w,'start')
        w.press('Edit Sketch');snap(w,'request');outcome(w);w.settled_tree();snap(w,'open');traced(w,'entry')
        if not w.inside() or what=='stair':return
        w.press('Finish Sketch');w.settled_tree();w.row(name);traced(w,'finish')
        w.press('Edit Sketch');snap(w,'again');outcome(w);w.settled_tree();snap(w,'opened');traced(w,'second')
        click(w,825,519);click(w,822,586);w.press('Release Reference');snap(w,'release');w.press('Finish Sketch')
        s=sketch_of(w.save_doc(),name)
        w.row('Extrude 3');w.settled_tree()
        say('DISK',w.run.name,s['points'][1],s['part_curves'],[n.get('name') for n in w.nodes() if n['role']=='static_text' and 'volume' in (n.get('name') or '')])
for v in sys.argv[2:]:
    for what in (['added'] if v in ('main','tree') else ['added','hidden','guide','stair']):
        try:simple(v,what,sys.argv[1])
        except Exception:traceback.print_exc()
