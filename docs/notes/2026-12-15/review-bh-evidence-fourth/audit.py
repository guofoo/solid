from pathlib import Path
import re,collections
s=Path(__file__).resolve().parent
seen=collections.defaultdict(list)
for p in sorted(Path('app/src').rglob('*.rs')):
 if 'tests' in p.parts or p.name=='tests.rs' or p.stem.endswith('_tests'):continue
 lines=p.read_text().splitlines()
 # Flag inline test blocks by their attribute and indentation. Keep the unfiltered grep alongside this index.
 test=False;skip=None;fn=''
 for i,l in enumerate(lines,1):
  q=l.strip()
  if skip!=None:
   if l.rstrip()==skip+'}':skip=None
   continue
  if not q or q.startswith('//'):continue
  if q.startswith(('#[cfg(test)]','#[test]')):test=True;continue
  if test:
   if q.startswith('#['):continue
   if not q.endswith(';') and not q.endswith('}'):skip=l[:len(l)-len(l.lstrip())]
   test=False;continue
  m=re.search(r'\bfn (\w+)\s*[(<]',l)
  if m:fn=m[1]
  if re.search(r'\.text\s*\(|\.text_input\s*\(|\.returned\s*\(|\.key_focus_lost\s*\(|FieldExit\b|\.commit_fields\s*\(|\b(?:apply_field|start_field_edit|enter_field|finish_displayed|start_dimension_edit|end_panel_input|hold_field_exits|enter_save_field|commit_reply_field|apply_deferred_field|save_in_hand|start_end_pick)\s*\(',l):
   seen[str(p)[8:],fn].append((i,q))
with (s/'reads.txt').open('w') as out:
 for (file,fn),ls in seen.items():
  for i,q in ls:print(f'{file}:{i} {fn}: {q}',file=out)
for (file,fn),ls in seen.items():
 if any('.text(' in q or 'FieldExit' in q or 'commit_fields(' in q for i,q in ls):print(file,fn,','.join(str(i) for i,q in ls if '.text(' in q or 'FieldExit' in q or 'commit_fields(' in q))
