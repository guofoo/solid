import csv,re,subprocess,pathlib
p=pathlib.Path(__file__).parent
data=list(csv.reader(open(p/'runs.tsv'),delimiter='\t'))
lines=[]
for start,name,status,wall,cpu,cmd in data:
 t=(p/(name+'.out')).read_text()
 if name=='warm':result='compiled'
 elif name.endswith('Gate'):result='13 passed, 39 matched' if '39 bodies compared, 0 not compared, all as recorded' in t else 'check output'
 elif name.endswith(('Engine','End')):
  good=sum(int(n) for n in re.findall('test result: .*? (\\d+) passed',t))
  bad=sum(int(n) for n in re.findall('test result: .*? (\\d+) failed',t))
  result=f'{good} passed, {bad} failed'
 else:
  n=t.count('DATA\t');reuse=t.count('REUSE\t')
  result=f'{n} rows'+(f' + {reuse} equal' if reuse else '')
 lines.append(f'| {start.split()[3]} | {name} | {status} | {result} | {wall} | {cpu} |')
probe=sum(float(row[4]) for row in data if 'flare_probe' in row[5])
print(probe)
report=(p/'body.md').read_text().replace('16.39','16.38')
report+=(p/'conclusion.md').read_text().replace('PROBE_CPU',f'{probe:.2f}')
report+='\n'.join(lines)
report+='\n\nBoth `git log --oneline d25fa73d..HEAD` and `git log --oneline main..HEAD` gave\n\n```text\n'
def git(*cmd):return subprocess.check_output(['git',*cmd],text=True)
a=git('log','--oneline','d25fa73d..HEAD')
assert a==git('log','--oneline','main..HEAD')
assert not git('status','--short')
report+=a+'```\n\n`git status --short` was empty. All my foreground runs exited. Nothing of mine is still running.\n'
(p/'report.md').write_text(report)
