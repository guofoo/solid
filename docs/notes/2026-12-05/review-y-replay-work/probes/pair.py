import sys
m,f=sys.argv[1],sys.argv[2]
L=open(f,errors='replace').read().split('\n')
st={'mut_fail':0,'mut_pass':0,'mut_err':0,'plain_fail':0,'plain_pass':0,'plain_err':0}
inside=False; mut=False; samples=[]
for l in L:
    if l.startswith('RY-TRIM-BEGIN'): inside=True; mut=False; continue
    if l.startswith('RY-MUT-APPLIED') and inside: mut=True; continue
    for tag,key in (('RY-INV-FAIL','fail'),('RY-INV-PASS','pass'),('RY-TRIM-ERR','err')):
        if l.startswith(tag) and inside:
            st[('mut_' if mut else 'plain_')+key]+=1; inside=False
            if mut and key=='err' and len(samples)<2: samples.append(l[:200])
fails=[l.split()[1] for l in L if l.startswith('test ') and l.rstrip().endswith('FAILED')]
res=[l for l in L if l.startswith('test result')]
print(f"{m} {f.split('/')[-1]}: mutated trims {st['mut_fail']+st['mut_pass']+st['mut_err']}: invariant failed {st['mut_fail']}, invariant PASSED {st['mut_pass']}, trim refused {st['mut_err']}; unmutated trims pass {st['plain_pass']} fail {st['plain_fail']} refused {st['plain_err']}; tests failed {len(fails)}: {' '.join(fails)}")
for s in samples: print("   ", s)
