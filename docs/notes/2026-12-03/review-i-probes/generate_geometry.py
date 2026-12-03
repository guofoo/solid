from pathlib import Path
import os
o=Path(os.environ['O'])
d=Path('crates/model/tests')
def write(name,s):
    (d/name).write_text(s)
    (o/'probes'/name).write_text(s)
def variant(name, changes):
    s=(d/f'{name}.rs').read_text()
    for a,b in changes:
        assert a in s,a
        s=s.replace(a,b)
    write('review_i_'+name+'.rs',s)
variant('up_to_next',[('9.9992','9.9996'),('10.0008','10.0004'),('[4., 4., 5.5]', '[4.02, 4.02, 5.5]'),('[0.001, 0.01, 0.03, -0.001, -0.01, -0.05]', '[0.0008, 0.012, 0.032, -0.0008, -0.012, -0.052]'),('14.999','14.998'),('place(0.001)','place(0.002)')])
variant('holes_from_planes',[('[(0.01, true), (-0.05, false)]','[(0.009, true), (-0.049, false)]'),('0.001,','0.0011,') ] if '0.001,' in (d/'holes_from_planes.rs').read_text() else [('[(0.01, true), (-0.05, false)]','[(0.009, true), (-0.049, false)]')])
variant('up_to_next_drills',[('doc.set_position(sketch, [20.,','doc.set_position(sketch, [19.99,'),('0.6','0.61')])
