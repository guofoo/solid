import subprocess, re, collections
diff = subprocess.run(['git','diff','-U0','main...HEAD','--','app/src','crates/model'],capture_output=True,text=True).stdout
file=None; out=collections.OrderedDict()
def fn_at(path, rev, line):
    try: src = subprocess.run(['git','show',f'{rev}:{path}'],capture_output=True,text=True).stdout.splitlines()
    except Exception: return '?'
    for i in range(min(line-1,len(src)-1), -1, -1):
        m = re.match(r'\s*(?:pub(?:\([a-z]+\))?\s+)?fn (\w+)', src[i])
        if m: return m[1]
    return '?'
cache={}
for l in diff.splitlines():
    if l.startswith('+++ '): file=l[6:] if l[4:6]=='b/' else None
    elif l.startswith('@@'):
        m=re.match(r'@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@',l); old=int(m[1]); new=int(m[3])
    elif l.startswith('-') and not l.startswith('---'):
        if re.search(r'assert|expect\(|panic|should_panic', l):
            k=(file, fn_at(file,'main',old)); out.setdefault(k,{'-':[],'+':[]})['-'].append(l[1:].strip()[:200])
        old+=1
    elif l.startswith('+') and not l.startswith('+++'):
        if re.search(r'assert|should_panic', l):
            k=(file, fn_at(file,'HEAD',new)); out.setdefault(k,{'-':[],'+':[]})['+'].append(l[1:].strip()[:200])
        new+=1
n=0
for (f,fn),v in out.items():
    if v['-']:
        n+=1; print(f'## {f} :: {fn}  (-{len(v["-"])} +{len(v["+"])})')
        for x in v['-']: print('  -', x)
        for x in v['+']: print('  +', x)
print('functions with removed assertions:', n)
