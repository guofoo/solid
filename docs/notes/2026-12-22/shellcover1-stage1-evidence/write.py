from pathlib import Path
get=lambda s:Path(s).read_text().strip()
report='\n\n'.join(get(s+'.md') for s in ['start','methods','results','formula','trials','conclusions','tail'])
report=report.replace('the limiting erosion, not a successful opening','the limiting erosion. No valid opening exists at that inset').replace('The two refusal counts fell outside the tables’ allowed range.', 'Success counts fell from 38 to 30 and 76 to 55.').replace('Which','Which').replace('max(0, 1.5 + (√2 − 1)u − u if the top is kept, omitting that final subtraction if open)','max(0, 1.5 + (√2 − 1)u − k), where k = u for a kept top and 0 for an open top')
report=report.replace('I reduced its offsets by ten and repeated the thin controls.', 'I repeated the 0.5 mm rows with offsets divided by ten. All three tables use the narrower grid at 0.5 mm.').replace('the aperture.','the aperture.')
counts=dict(compileFine='1 binary',fineCentred='24 rows',finalCheck='620 + 220 pairs',build='model + engine',paths='link paths',compileTrace='compile failed',ct2='1 binary',trace='4 places',cd1='1 binary',diag='9 unions',cd2='1 binary',detail='5 unions',cg='1 binary',sample='8 rows',primary='183 rows',co='1 binary',other='10 readings',cb='1 binary',rest='413, 11 input limits',fine='24 rows',cr='1 binary',rerun='45, all 11 recovered',cpins='compile failed',cpins2='1 binary',pins='448 readings',cproof='1 binary',proof='3 replays',bounds='222, 220 distinct',buildlocal='model + engine',compilelocal='1 binary',local='620 rows',localout='5/5 failed',localin='5/5 passed',localbounds='220 rows',buildguard='model + engine',compileguard='1 binary',guard='620 rows',guardout='102/102 failed',guardin='102/102 passed',compilepinsB='1 binary',pinsB='448 readings',trace4='4 places',guardbounds='220 rows',ccapsB='1 binary',capsB='448 readings',buildBase='model + engine',ccapsBase='1 binary',capsBase='448 readings',verify='620 + 220 pairs',capsCompare='448 pairs')
report+='\n\n```text\nStart     Run           Exit    s  Count\n'
for line in get('times').splitlines():
 n,start,rc,s=line.split('\t')
 report+=f"{start.split()[3]}  {n:14} {rc:>3} {s:>4}  {counts[n]}\n"
assert not get('status')
report+='''```

Skipped the app, window, demos, full suites, separate command route, combined trials and a full Cartesian sweep of secondary walls and openings. I bracketed selected coverage transitions. Other signs, intervening reversals, wall accuracy beyond the rays and the small exact-volume misses remain open. No platform or test changes. Both trial commits were reverted. `git diff 769d41e0 HEAD` and `git status --short` are empty. All foreground runs exited. Nothing of mine is running. No process listing, load or priority commands were used.

`git log --oneline main..HEAD`

```text
'''+get('history')+'\n```\n'
Path('report.md').write_text(report)
