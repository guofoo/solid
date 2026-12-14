import re,sys
for f in sys.argv[1:]:
    cell=None; test=None; group=[]; seen={}
    for line in open(f):
        line=line.rstrip('\n')
        m=re.match(r'test (\S+) \.\.\.',line)
        if m: test=m.group(1); cell=None
        if 'FINISHTIE CELL' in line: cell=line.split('FINISHTIE CELL ',1)[1]
        elif 'FINISHTIE strip' in line: group.append(line.split('FINISHTIE strip ',1)[1])
        elif 'FINISHTIE end' in line:
            key=(test,cell,tuple(group))
            seen[key]=seen.get(key,0)+1
            group=[]
    for (test,cell,g),n in seen.items():
        print(f"== {f} | {test} | {cell} | x{n}")
        for s in g: print("   ",s)
