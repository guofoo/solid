from window import *
name=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch 1"' in t,'cap and driving sketch')
press('Sketch 1');press('Edit Sketch');press('Trim')
pending='checking exact geometry'
t=waitfor(lambda t:pending in t,'a still-building exact body before the click')
(out/(name+'-pending.ui')).write_text(t)
click(838,264)
t=status()
(out/(name+'-cut.ui')).write_text(t)
print('still checking after trim:',pending in t,flush=True)
assert 'Trimmed Line 8 between Line 9 and its end' in t or 'Trimmed Line 8 between its end and Line 9' in t
save(name+'.solid',name+'-trimmed')
press('Finish Sketch');press('Hole 2')
t=waitfor(lambda t:any('volume 85877.942 mm3' in l and 'checking exact geometry' not in l for l in t.splitlines()),'displayed final volume 85877.942 mm³')
(out/(name+'-exact.ui')).write_text(t)
print('\n'.join(l for l in t.splitlines() if 'volume 85877.942' in l),flush=True)

