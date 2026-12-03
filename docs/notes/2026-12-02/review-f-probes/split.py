import subprocess,re,collections,difflib
def git(*a):return subprocess.check_output(['git',*a],text=True)
def funcs(src):
 lines=src.splitlines()
 for i,line in enumerate(lines):
  m=re.match(r'^(\s*)(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+(\w+)\s*[(<]',line)
  if not m:continue
  indent,name=m.groups();body=[line]
  if line.split('//')[0].rstrip().endswith('}'):pass
  else:
   for l in lines[i+1:]:
    body.append(l)
    if re.match(r'^'+re.escape(indent)+r'\}\s*(?://.*)?$',l):break
  b='\n'.join(body);b=b[b.find('{'):]
  b=re.sub(r'(?m)^\s*//.*','',b)
  yield name,re.sub(r'\s+','',b)
base='26e9a45^1';tip='26e9a45^2'
old=list(funcs(git('show',base+':app/src/main.rs')))
new=collections.defaultdict(list)
for p in git('ls-tree','-r','--name-only',tip,'app/src').splitlines():
 if p.endswith('.rs'):
  for name,b in funcs(git('show',tip+':'+p)):new[name].append((b,p))
for name,b in old:
 if not any(t==b for t,_ in new[name]):
  opts=new[name];t,p=max(opts,key=lambda o:difflib.SequenceMatcher(None,b,o[0],autojunk=False).ratio()) if opts else ('','')
  print(name,p,'old/new bytes',len(b),len(t))
  if len(b)<3200 and len(t)<3200:print('  ',[(b[a:c][:150],t[d:e][:150]) for tag,a,c,d,e in difflib.SequenceMatcher(None,b,t,autojunk=False).get_opcodes() if tag!='equal'][:12])
print('total old',len(old))

