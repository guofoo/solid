from pathlib import Path
import ast,os,re
o=Path(os.environ['O']);report=o/'review-i3.md';s=report.read_text()
if '## Confirmed findings' in s:raise SystemExit('The ranked report is already written')
prefix=s[:s.index('## New findings')]
prefix=prefix.replace('Withdraw v0.34. Cancelling Plane can leave a body selected for immediate deletion, and an exact crossed-drill part displays an incorrect volume.','Withdraw v0.34. Cancelling a command can make Delete erase an existing sketch or body, deleting a cutter can silently move a hole 4 mm, and exact volumes can display an incorrect last digit.')
prefix=prefix.replace('Changed-set worker receipt is being checked separately.', 'The changed-set worker committed exactly the chosen edges. [Worker receipt](i3logs/finish-exact)').replace('Repaired on the no-click path.', 'Repaired, but see finding 6 for a named edge on a resized preview.').replace('Repaired. The base-plane and reference-plane projections','Repaired, but see finding 9 for a surviving Intersect operand. The base-plane and reference-plane projections').replace('Repaired for the requested owner plus sketch.','Repaired for the requested owner plus sketch, but see finding 3 for two owned sketches.').replace('Repaired. Injecting a final exception','Repaired, but a helper can still end a demo early. Injecting a final exception').replace('Repaired. The escaped absolute','Repaired, but see finding 17 for another legal escape. The escaped absolute')
prefix += 'Archive replay output includes two old app assertions that unwrap an exact result where the repaired model returns a missing-edge error, and an old model assertion that unwraps a Hole the repaired planner removes. I inspected those outcomes and reran the affected cases with the new expected state. The files include the original receipts and the adapted controls. [Old app probes](i3logs/app-replay2) · [Old model probes](i3logs/replay-model) · [Radial controls](i3logs/radial-complete) · [Edge controls](i3logs/finish-exact)\n\n'
rows=[]
for line in s.splitlines():
 if re.match(r'^(?:\d+\.|-) \*\*CONFIRMED',line):rows.append(re.sub(r'^(?:\d+\.|-) ','',line))
def get(key):return next(line for line in rows if key in line)
keys=['app/src/planes.rs:245','app/src/commands/picking.rs:239','crates/model/src/document/deletion.rs:196','crates/model/src/document/delete_plan.rs:181','crates/engine/src/digits.rs:119','crates/engine/src/edge_set.rs:23','crates/model/src/document/sketch/ties.rs:195','crates/model/src/document/extrusions.rs:263','crates/model/src/document/finish.rs:320','app/src/commands.rs:382','app/src/history.rs:107','crates/model/src/document/part_names.rs:58','lost display precision','demos/lib/gate.sh:14','app/src/tests/clocks.rs:37','app/src/tests/seam.rs:79','app/src/tests/temp_places.rs:152']
finds=[]
for idx,key in enumerate(keys,1):
 item=get(key)
 if idx==2:item+=' A command-first cut refused by its worker (“The cut removes no material”) also left the picked sketch deletable. Selecting the sketch before starting the command was the control. [Worker refusal and saved documents](i3logs/worker-pick)'
 if idx==3:item=item.replace('deletion.rs:196','deletion.rs:195')
 if idx==5:item=item.replace('digits.rs:119','digits.rs:144').replace('and `:177`','and `:179`')
 if idx==7:item=item.replace('ties.rs:195','ties.rs:194')
 if idx==10:item=item.replace('commands.rs:382','commands.rs:386')+' A release window with a loose sketch on the box’s named top face saved a new Plane 1 made from that pick. [File and window receipt](i3logs/replace-exact-window)'
 if idx==11:item=item.replace('combine.rs:676','combine.rs:681')+' After all root and nested jobs finished, five of five direct-face runs still reported ten of twelve. [Drain and count](i3logs/settled-counts)'
 if idx==12:item=item.replace('part_names.rs:58','part_names.rs:60')+' A second route also produced two Peg headings. Name the second part Peg, Intersect it with the first, rename the visible part Peg, then remove the Intersect. Both operands now display Peg. [Revealed operands](i3logs/names-all)'
 if idx==14:item+=' Both incomplete scripts ended textually in `demo_passed` and also passed the repository’s demo source guard. [Guard and gate together](i3logs/verdict-guard)'
 if idx==15:item+=' The unchanged guard also admitted a thirteenth occurrence of an allowed literal. A tagged modelling test uses a fixed 120-second allowance and asserts exactness at `crates/model/tests/fitted_edges.rs:33`. The repository gives tests 900 seconds. [Compiler check](i3logs/guards-compiled) · [Duplicate allowance](i3logs/guards-extra)'
 if idx==16:item+=' Even `(&n.description) == "Top"` passed the guard and compiled against the tagged engine. [Compiler check](i3logs/guards-compiled)'
 finds.append(f'{idx}. '+item)
out=prefix+'## Confirmed findings\n\nSeventeen findings. Three involve loss of work, four wrong geometry or numbers, and ten wrong behaviour. No cosmetic or suspected findings.\n\n'+'\n\n'.join(finds)+'\n\n## Probe results\n\n### Delete and its dependencies\n\nThe table records actual removals and the resulting history after reopening the saved file. A hidden question in the model is never counted as a bar shown to the designer. Row numbers are document IDs. “Same” compares files saved before deletion and after one Undo. [Source of fixtures and probe](probes3/i3_table.rs) · [Full receipts](i3logs/table-final)\n\n'
out+='| Case and selected ID | Visible question or immediate receipt | Gone | Remaining rows | Rebuild after reopen | Undo bytes |\n|---|---|---|---|---|---|\n'
cases=[];last={}
for line in (o/'i3logs/table-final').read_text().splitlines():
 if line.startswith('CASE '):
  m=re.fullmatch(r'CASE (.+?) selected=(\[.*?\]) asked=(true|false) bar=(.*?) listed=(\[.*?\]) gone=(\[.*?\]) receipt=Ok\("(.*)"\) survivors=(.*)',line)
  if not m:raise ValueError(line)
  key,sel,ask,bar,planned,gone,receipt,remain=m.groups()
  case=dict(key=key,sel=sel,bar=bar if ask=='true' else 'No bar. '+receipt,gone=gone,remain=', '.join(f'{i} {n}' for i,n in ast.literal_eval(remain)) or 'Empty',state=[],same='?');cases.append(case);last[key]=case
 elif line.startswith('STATE '):
  key=line.split()[1];last[key]['state'].append(line.split('failures=',1)[-1])
 elif line.startswith('UNDO '):
  key=line.split()[1];last[key]['same']='Same' if line.endswith('true') else 'Changed (finding 8)'
for c in sorted(cases,key=lambda c:(c['key'],c['sel'])):
 state='Built' if c['state'] else 'No body';err=[v for v in c['state'] if v!='[] waiting=[]']
 if err:state=', '.join(err)
 if c['key']=='tray-hole-and-its-support':state='Body built. Loose Sketch 3 failed'
 out+=f"| {c['key']} {c['sel']} | {c['bar']} | {c['gone']} | {c['remain']} | {state} | {c['same']} |\n"
tmp=report.with_suffix('.part');tmp.write_text(out);os.replace(tmp,report)
