"""Compare two Solid files: the text with numbers taken out must match exactly; numbers by size of move.
usage: cmp.py A B  -> prints: status skeleton_equal max_move where n_changed int_changes"""
import re, sys
NUM = re.compile(r'-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?')
def split(t):
    nums = NUM.findall(t)
    return NUM.sub('#', t), nums
def compare(a, b):
    sa, na = split(a); sb, nb = split(b)
    if sa != sb or len(na) != len(nb):
        # find first differing line
        la, lb = a.splitlines(), b.splitlines()
        for i,(x,y) in enumerate(zip(la,lb)):
            if NUM.sub('#',x)!=NUM.sub('#',y):
                return dict(skeleton=False, first=(i+1, x.strip()[:120], y.strip()[:120]))
        return dict(skeleton=False, first=(min(len(la),len(lb)), 'length', f'{len(la)} vs {len(lb)}'))
    worst, where, changed, ints = 0.0, None, 0, []
    # line numbers for where
    pos = [m.start() for m in NUM.finditer(a)]
    for k,(x,y) in enumerate(zip(na,nb)):
        if x == y: continue
        changed += 1
        isint = not any(c in x+y for c in '.eE')
        if isint: ints.append((x,y))
        d = abs(float(x)-float(y))
        if d > worst:
            worst = d; line = a.count('\n',0,pos[k])+1; where=(line, x, y)
    return dict(skeleton=True, worst=worst, where=where, changed=changed, ints=ints)
if __name__ == '__main__':
    a = open(sys.argv[1]).read(); b = open(sys.argv[2]).read()
    print(compare(a,b))
