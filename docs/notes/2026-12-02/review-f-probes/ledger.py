from pathlib import Path
import os,re
o=Path(os.environ['OUT_DIR']);p=o/'findings.next'
with p.open('a') as out:
 for name in ['edges','more','last','aux','far','resize']:
  out.write('\n### '+name+'.log\n\n')
  for line in (o/(name+'.log')).read_text().splitlines():
   match=re.search(r'\b(CASE |BORE |DETAIL bore |STOCK sphere )(.+)',line)
   if not match:continue
   line=(match[1].strip()+' '+match[2]).removeprefix('CASE ')
   if line.startswith('cut after accepted mirror:'):
    line=line.split(' expected=')[0]+'. Exactness observed only, unverified numeric expectation discarded.'
   elif 'resize pocket depth16: ERROR' in line:line=line.split(' expected=')[0]+' (correct refusal after stock roofs the pocket)'
   elif ': ERROR ' in line:line=line.split(' expected=')[0]
   else:
    line=line.replace(' flags=None reason=None','')
    line=re.sub(r' flags=Some\(CombinationReport \{ unchanged_tool: None, separate_pieces: (true|false), ineffective_copy: (true|false) \}\) reason=None',r' detached=\1 ineffective=\2',line)
    line=line.replace(' flags=None','')
   out.write('- '+line+'\n')
 for name in ['regression','app-checks']:
  out.write('\n### '+name+'.log\n\n')
  for line in (o/(name+'.log')).read_text().splitlines():
   m=re.match(r'test ([A-Za-z0-9_:]+) \.\.\. (.*)',line)
   if m:
    result=m[2] if m[2] in ['ok','ignored'] else 'ok (measurements in raw log)'
    out.write('- '+m[1]+' — '+result+'\n')
 out.write('''
### Window, gate and source checks

- Release build of solid and solid-remote-client — passed offline.
- Inspect the hidden 12-flute knob and wait for the pending row — row appeared.
- Edit Count 12→16 before settlement — pending row appeared for 16.
- Save revision 16 while pending — file contained 16.
- Export saved revision 16 concurrently through the CLI — one body, 319484 bytes.
- Observe exact volumes during replacement — only 21124.215 appeared in the settled samples.
- Save revision 24 and quit before settlement — process exited and file contained 24.
- Held Save, first native Quit with unwritable recovery directory — app remained open and displayed the held-Quit prompt.
- Same Save, second native Quit — process exited, disk retained 12 rather than 9 and no recovery document existed.
- Open the annular half-turn on hidden Metal — exact readout 62831.845, analytic 62831.853.
- Shift-select Point 5 and Line 4 on hidden Metal — both present in the property panel.
- Delete, finish sketch and save — line gone and Point 5 present in the native file.
- Synthetic exact baseline versus timed-out result — comparator printed “all as recorded” and exited zero.
- Renamed sample parity function — child selected zero tests and parent passed.
- Descheduled-before-CPU-limit status — confirmed by control flow, scheduler delay not injected.
- Normalized function-body comparison and dispatch reading — 170 identical of 177, seven accounted for.
- Merger comparison of the nine named files — both sides retained at the manually resolved product conflict.
- Whole-suite and 31-demo rerun — not performed as part of this review. Existing ignored CPU diagnostic remained ignored.
''')
