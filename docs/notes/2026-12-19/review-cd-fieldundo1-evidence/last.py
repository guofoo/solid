from custom import *
for side in ['base','head']:
    setup(side)
    code=base(p)+'\n'+s[s.index('pub(crate) const UNHELD'):s.index('const ROW_0:')] if side=='base' else s
    code=code.replace('if rebound || input.text() != value {','if rebound || input.text() != value { CD.with(|c|c.set([c.get()[0]+1,c.get()[1]]));').replace('let text = input.text();\n    input.set_text(cx, &text);','CD.with(|c|c.set([c.get()[0],c.get()[1]+1]));let text = input.text();\n    input.set_text(cx, &text);')
    p.write_text(code+'\nthread_local!{pub(crate) static CD:std::cell::Cell<[usize;2]>=const{std::cell::Cell::new([0;2])};}\n')
    v.write_text(head(v))
    code=(root/'last.rs').read_text()
    if side=='base':code='#[test]\nfn cd_driving'+code.split('fn cd_driving')[1]
    u.write_text(head(u)+code)
    run('transfer-'+side,'cd_driving','cd_transitions')
