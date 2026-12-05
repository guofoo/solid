from pathlib import Path
import sys,csv,re,collections,runpy
r=Path(__file__).resolve().parents[1];p=lambda f:list(csv.DictReader((r/f).open(),delimiter='\t'));q=p('comparison-primary.tsv');qs=p('comparison-all.tsv');phy=p('physical-reference.tsv');c=p('physical-completeness.tsv');err=(r/'comparison-errors.tsv').read_text().splitlines();H=runpy.run_path(str(r/'probes/comparison.py'))
# Compensate for the distinction between absent fields and identical text in an accepted scene.
groups=collections.Counter();counts=collections.Counter()
for n in {x['document'] for x in phy}:groups[n.split('/')[0]]+=1
for x in phy:counts['same' if x['branch panel']==x['frozen main panel'] else 'different']+=1
miss=[a for a in q if not a['reference']];other=[a for a in qs if not a['reference']]
primary=[a for a in q if a['group'] in 'WEG'];side=[a for a in q if a['group'] in 'STC']
with (r/'unverified-other-faces.tsv').open('w') as f:
 w=csv.DictWriter(f,fieldnames=qs[0].keys(),delimiter='\t',lineterminator='\n');w.writeheader();w.writerows(other)
with (r/'side-characters.tsv').open('w') as f:
 w=csv.DictWriter(f,fieldnames=q[0].keys(),delimiter='\t',lineterminator='\n');w.writeheader();w.writerows(side)
text='\n## Coverage, repeatability and checks not run\n\n'
text+='The two GUI captures include '+', '.join(f'{v} {k}' for k,v in sorted(groups.items()))+' root selections. W is the original review, E the engineer’s saved stages and at-origin N3 documents, G the gate, S the new cases, T the eccentric tubes and C the two mass witnesses. The six panel fields give '+str(counts['same'])+' identical and '+str(counts['different'])+' differing pairs, including the extra documents and fallback-to-input panels. Individual face text comes from the native display harness. [All actual panel pairs and their references](replay/physical-reference.tsv) · [Actual differences only](replay/physical-differences.tsv) · [Selection completeness](replay/physical-completeness.tsv).\n\n'
if c:text+='There are '+str(len(c))+' capture entries awaiting a final or matched panel; the completeness file names them. The numeric ledger counts only paired final worker results.\n\n'
text+='The native survey contains '+str(len(primary))+' original/engineer/gate property pairs and '+str(len(side))+' new ones. '+str(len(miss))+' primary pairs lack a numerical design or independent surface reference. The extended face ledger keeps every returned index, including '+str(len(other))+' property entries without a separate oracle. A blank cell means unverified. [Every unverified primary entry](replay/unverified-reference.tsv) · [Unverified entries including additional faces](replay/unverified-other-faces.tsv) · [All 30 new root/property sets](replay/side-characters.tsv).\n\n'
text+='A refused final feature has no final-body reference to compare. The app can explicitly show the last successful feature. For example concentric.solid says “Feature 3 failed. The hole axis no longer meets the body. Showing Feature 2”. I associated those panel characters with the preceding feature rather than attributing its volume to the requested cut. Both the model error and the physical readout are retained. Operational success and measurement accuracy are separate columns in the evidence.\n\n'
text+='For the 243 engineer recipes I did not synthesize 243 extra document files. The frozen and branch release worker harnesses replay every recipe, including every million-millimetre translation. '+str(groups['E'])+' saved or reconstructed recipe selections were also opened on both real windows. I did not manually click each returned face. The native sweep exercises the same bounded face-area and formatter calls as a pick, for all supplied indices. I did not change release watchdog or build allowances.\n\n'
text+='Most numerical references are design integrals. Where such a calculation was unavailable I independently integrated the exported surface in Python. It reads the STEP topology, integrates area and first moments over its boundaries and translates moments back to the part frame. This measures the exported representation, which can carry fitted-edge error. It is weaker evidence of design intent than a closed form. The underlying file for each supplemental entry is listed. Faces with unique candidate areas were matched by geometry; clipped arcs and symmetric split faces were integrated separately when needed. [STEP references](replay/step-references.tsv) · [Independent code](replay/probes/step-quantities.py) · [Clipped faces, caps, curved sweeps and lofts](replay/probes/surface-oracles.py) · [First moments and spline-cut faces](replay/probes/remaining-surfaces.py).\n\n'
text+='I tried a STEP export from gate copies truncated by feature ID as an auxiliary face check. Four files had dependencies with larger IDs, so that construction failed. I discarded those temporary files and exported the actual tagged recipe without truncation in a separate native probe. The deliberate Sweep and Loft triangle routes have no exact STEP export; their sweep/section integrals are in the ledger. [Selected gate bodies](replay/recipe-gate.log) · [Selected engineer bodies](replay/recipe-author.log) · [Disjoint components](replay/multi-step.log).\n\n'
first=p('first-worker-representation.tsv')
if first:
 text+='In the first native pass the following had different final exact/triangle states. This table retains that run independently of the comparison ledger. Where a fresh pair returned exact bodies, the main count uses this repeated pair.\n\n'
 for x in first:
  n=x['document'];extra='';key=n.replace('/','~');reps=[]
  for b in ['head','main']:
   f=r/(b+'-retry-'+key+'.tsv')
   if f.exists():
    lines=[s.split('\t') for s in f.read_text().splitlines() if '\tv\t' in s]
    if lines:reps.append(lines[0][5]+' '+('exact' if lines[0][7]=='true' else 'approximate'))
  if reps:extra=' Repeat '+ ' / '.join(reps)+'.'
  text+='- '+n+' first returned '+x['first branch volume']+' (branch exact '+x['branch exact']+') / '+x['first main volume']+' (main exact '+x['main exact']+').'+extra+'\n'
 text+='\nThe knob2 discrepancy cleared on repeat and the two separate knob2 gate files agree when exact. The first-pass change in face count also changed which surface was face zero. The displayed warning, tested state and retry are distinct from the two reproducible N-110 counterexamples. [First worker pass](replay/first-worker-representation.tsv) · [Fresh runs](replay/worker-retries.log).\n\n'
text+='The four ignored app tests are the existing manual timing/latency checks and the test that separately replays every demo against the solver. I ran the complete requested app test crate with its default ignored flags, plus the sanctioned real demo gate. No manual persistence or export-dialog test was requested by this replay. I did not rerun the shelved first implementation’s mutation suite. All new mutation and measurement evidence here is for a3951c3a.\n'
(r/'coverage-note.md').write_text(text)
