import sys,os,pathlib,collections
p=pathlib.Path(os.environ['P'])
for arg in sys.argv[1:]:
 path=p/('h-'+arg)
 out=[]
 trace='-'
 for s in path.with_suffix('.err').read_text().splitlines():
    if s.startswith('START'): trace='-'
    if s.startswith('TRACE'):trace=s.split()[1]
    if not s.startswith('ROW\t'):continue
    v=s.split('\t')[1:]
    if v[4]=='refused':v=v[:5]+['-']*8+v[5:]
    else:v+=['-']
    out.append(v+[trace])
 path.with_suffix('.tsv').write_text('id\tcpu\thandV\thandA\troute\tV\tA\twrittenV\twrittenA\tstepV\tstepA\twithin\traw\terror\ttool\n'+''.join('\t'.join(row)+'\n' for row in out))
 print(arg,len(out),sum(float(r[1]) for r in out),max([float(r[1]) for r in out] or [0]))
 print(collections.Counter((r[-1],r[4],r[11],r[12]) for r in out))
 print(collections.Counter(r[13][:43] for r in out if r[4]=='refused').most_common(10))
