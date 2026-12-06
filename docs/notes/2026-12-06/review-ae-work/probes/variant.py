# rule A's once-used half replaced by the binormal: the pair offered and pick_seam_curve asked
import sys
p=sys.argv[1]; t=open(p).read()
old="""                        match (inside(pair.near), inside(pair.far)) {
                            (false, true) => uv_curves = vec![pair.moved],"""
new="""                        match (true, true) {
                            (false, true) => uv_curves = vec![pair.moved],"""
assert t.count(old)==1
t=t.replace(old,new)
open(p,'w').write(t)
print('variant applied')
