import os,re,subprocess,time
R='/Users/edwardtan/git/solid-new/.worktrees/tester/target/release/solid-remote'; P=os.environ['P']
def rc(*a): return subprocess.run([R,P,*a],capture_output=True,text=True).stdout
node=rc('ui','find','role=text_field','nth=1'); m=re.search(r'#([a-f0-9]+) text_field(?: ="([^"]*)")?',node)
rc('ui','type',f'node={m[1]}','t=15','from=0',f'to={len(m[2] or "")}'); rc('key','c=ReturnKey')
seen=[]
t0=time.time()
while time.time()-t0<15:
    u=rc('ui')
    st=re.findall(r'static_text "([^"]*)" 11,789',u)
    rows=tuple(sorted(set(re.findall(r'button "([^"]*\((?:failed|checking|waiting[^)]*)\))"',u))))
    key=(st[0] if st else '', rows)
    if key not in seen:
        seen.append(key); print(round(time.time()-t0,2), key)
    time.sleep(.05)
