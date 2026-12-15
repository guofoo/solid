from results import *
path=root/'report.md'
intro=path.read_text().split('## Window accounting')[0].rstrip()
out=[intro,'','## Window accounting','',f'{len(records)//3} hidden starts including exploratory runs. Every PID returned a successful remote quit, exited with status 0 and was absent in its pgrep check. [Process records](processes.txt) and [build output](build.txt) are local to this folder. The worktree was clean on completion.','','## Reading the tables','',
'W and H are Width and Height. RU and RV are the rectangle centre, PU and PV the first point, CU and CV the circle centre, D Diameter and K Corners. SX and SY are the two spacings. The paired readings in the table have been compared. Each single displayed value is both the saved measurement and the panel reading. U means “Updated outline”. S means the preceding Save receipt persisted. C means “The constraints kept the outline at its current values”. P means “Updated the sketch row.” and R means “The sketch pattern already has these settings.” Other receipt codes are expanded below. A dash means the field disappeared. The sort is for the first Return. For a lost pick the panel reading is from reselecting the surviving side.','']
code={'Updated outline':'U','The constraints kept the outline at its current values':'C','Updated the sketch row.':'P','The sketch pattern already has these settings.':'R'}
def token(text):
 if text.startswith('Saved '):return 'S'
 if text not in code:code[text]=str(len(code)-3)
 return code[text]
for section,rows in groups.items():
 out.extend(['### '+section,'','| Field and hold | Before | Typed | First | Second | Third | Bar 1 / 2 / 3 | First outcome |','|---|---|---|---|---|---|---|---|'])
 for key in dict.fromkeys(r['cell'] for r in rows):
  case=[r for r in rows if r['cell']==key]
  assert all(r['file']==r['properties'] for r in case)
  vs=[r['file'] for r in case]+['—']*(4-len(case))
  bars=[token(r['bar']) for r in case[1:]]+['—']*(4-len(case))
  out.append('| '+' | '.join([key,vs[0],case[0]['wanted'],*vs[1:],' / '.join(bars),case[1]['sort']])+' |')
 out.append('')
out.extend(['### Receipt key','','| Code | Exact bar text |','|---|---|'])
for bar,num in code.items():
 if num.isdigit():out.append(f'| {num} | {bar} |')
out.extend(['','### Control for each silent miss','','Where the field represents a tuple or has no pickable centre, the control is a proxy. For ordinary rectangle centres the tested Length is equivalent only with one side fixed. A dash under movement is a refusal before entry. The [raw dimension table](dimensions.csv) gives the exact sentences and coordinates for the additional successful and refused controls.','','| Silent cell | Requested control | Result after Value, or placement refusal | Original points moved | After removal |','|---|---|---|---|---|'])
for row in union:
 if row['attempt']!=1 or row['sort']!='silent':continue
 name=row['cell']
 if name.startswith('slot'):
  mode='cap' if name=='slotwidth' else 'axis'
  ui=(parts/('slot-'+mode)/'result.txt').read_text()
  msg=re.search('static_text "(The driving dimension is redundant[^"]+)"',ui)[1]
  out.append('| '+name+' | '+('Radius 8' if mode=='cap' else 'First centre to axis 10')+' | '+msg+' | — | — |')
  continue
 candidates=[r for r in trials if r['control'] in ['dim-'+name,'dimaxis-'+name]]
 assert len(candidates)==1,name
 r=candidates[0]
 kind='Axis distance' if r['control'].startswith('dimaxis') or name.startswith('K-') else 'Diameter' if name.startswith('D-') else 'Length'
 message=r['changed'] or r['place']
 out.append('| '+' | '.join([name,kind+' '+r['wanted'],message,r['moved'] or '—','Same pose' if r['changed'] else '—'])+' |')
path.write_text('\n'.join(out)+'\n')
print('table lines',len(out),'receipts',len(code))
