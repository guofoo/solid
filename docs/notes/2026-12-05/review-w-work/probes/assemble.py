from pathlib import Path
import json,re,subprocess,sys,collections
from matrix import *
from render_summary_parts import parts
from render_cost import sections
from render_mutations import run
from render_matrix import render
section=o/'probes'
subprocess.run([sys.executable,section/'area-centre.py'],stdout=(o/'area-faults.txt').open('w'),check=True)
render();parts();run();sections()
subprocess.run([sys.executable,section/'history_table.py'],check=True)
def get(loc):return (o/loc).read_text()
front=get('probes/front.txt')
q=[l for l in data() if l[2] and l[10] and l[10][14]=='[]']
front=front.replace('All 180 exact configurations','All '+str(len(q))+' exact configurations').replace('in 27 configurations','in '+str(sum(abs(l[6]-l[7])>.0005 for l in q))+' configurations')
front=front.replace('Twenty-two raw volume intervals miss.',str(sum(not check(l[6],l[7],l[8]) for l in q))+' raw volume intervals miss.')
ac=get('area-section.md');rows=get('area-centre.tsv').splitlines()
a=[s for s in rows if '\tarea\t' in s];c=[s for s in rows if s not in a]
ac=ac.replace('### Additional surface area and centre checks\n\n','### Additional surface area and centre checks\n\n'+f'{sum(x.endswith("True") for x in a)}/{len(a)} area intervals and {sum(x.endswith("True") for x in c)}/{len(c)} checked centre-coordinate intervals contained their independent references. Values are computed from the saved document. For very shallow spherical caps I used πh(4R−h) with the serialized binary cutting-plane position and 55-digit decimal arithmetic.\n\n')
extra='''The supplemental transverse cone controls use a second, independent integral. A tapered stock with radius 6−y/3 loses ∫2√(r(y)²−z²) over the transverse Ø4 drill disc. Integrating in Cartesian strips and in polar coordinates agrees to 1e−13 mm³, both on the centreline and at a 2.2 mm offset. A crosswise conical tool in R9 stock removes 230.825034014744 mm³ by integrating each tool disc clipped by the stock chord. The pointed, revolved-triangle control gives an accepted exact counterpart to the faceted primitive. See `side-cone-oracles.log` and `probes/side_cones.py`.\n\n'''
part3=get('probes/part3.txt').replace('Other reference constructions',extra+'Other reference constructions')
exc=get('exchange.log')
pairs=collections.defaultdict(dict)
for name,mode,digest in re.findall(r'^(\S+) (head|main) STEP data (\S+)',exc,re.M):pairs[name][mode]=digest
same=sorted(n for n,p in pairs.items() if p.get('main')==p.get('head'))
extra='''I exported nine named copies through both release binaries. Seven succeeded on each. The STEP DATA sections have identical SHA-256 digests between the two binaries for '''+', '.join(same)+'''. In the split body both serialized solids give 10800 mm³. The independent roots export as 1320 and 90π. The other two exports explicitly refused on both releases. The two-arc torus failed the closed-positive-solid check, and the crossed bores with 1e−5 offset failed triangulation of five boundary edges on face 6. For the drilled sphere the STEP reader gives **7147.237329418903**, the imported B-rep kernel **7147.237530888321** and the new measure **128.537360347940**. The source representation retains material even when the window says zero. See `exchange.log`.\n\n'''
part3=part3.replace('## 3. Attack',extra+'## 3. Attack')
atk=get('attack-section.md')+'''On the exact equal-radius saddle, 1,996 samples on the cylindrical intersection used the unmodified curve. The two branches are the planes y=x and y=−x, and all 1,964 samples more than 1e−8 mm from the crossing stayed on the fitted branch. At a 0.0001 axial offset 16,480 samples went through correction, with maximum movement 0.000228608036 mm. None of the tested points switched cylindrical quadrant. This test by itself cannot prove continuation on every possible curve. See `probes/saddle_nodes.py`, `saddle-nodes-summary.log`. Counts include repeated evaluations by the measurement driver.\n\nA cut at **x=3** supplies an independently verified failure of the inner closest-surface iteration at `crates/engine/src/exact/measure.rs:239–262`. The point (3.0000000000, −9.0218210052, 7.3216627722) lies on both the plane and the radius-12 sphere. After all 50 steps, the function returned the surface point (−2.1018695575, −11.7423383247, −1.3037005145), **10.3839866764 mm away**, including 4.4927991373 mm of reported normal miss. The accepted kernel volume is **4948.007720028526**, the new integral **2714.336052701582 ±4954.205212073334**, the closed volume **4948.008429403924**. The window writes **0 mm³**. The allowance contains this truth. The same cut on Z has tiny residual and misses even its widened bound. See `sphere-plane-x3-foot.log`, `sphere-plane-x3-nodes.log`, `foot-window.log`.\n\n'''
basefile=o/'main-bound-references.tsv'
if basefile.exists():
 atk+='For the drilled ball, the old volume and area half-widths were 0.0492822483 mm³ and 0.00582088254 mm², and both enclosed the independent references. The original kernel half-width for the unequal crossed-bores counterexample was **0.000813558749** around 45350.055996897900, which contains 45350.05601040144. The head expands only to the old central value, discarding the far side of that original uncertainty. For the translated Ø7 bore the previous volume half-width was 0.00000148814836, and the shallow frustum’s previous centre half-width was 0.00000001440277. See `main-bound-references.tsv`.\n\n'
mut=get('mutation-section.md')
sums=lambda text:tuple(sum(g) for g in zip(*(map(int,x) for x in re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',text))))
tot=sums(get('quadrature-all-engine-app.log'))
if tot:mut+=f'The extra full engine and app sweep under the quadrature-only mutation returned {tot[0]} passed, {tot[1]} failed, {tot[2]} ignored. The only failing targets were facet_table and plane_frames.\n\n'
for mode in ['edge','kernel']:
 for target in ['mass-bin','kernel-decisions']:
  p=o/(mode+'-'+target+'.log')
  if not p.exists():continue
  body=p.read_text();total=sums(body)
  if total:
   failed=re.findall(r'^test (.*?) \.\.\. FAILED$',body,re.M)
   mut+=f'Additional {mode} / {target} replay: {total[0]} passed, {total[1]} failed, {total[2]} ignored. '+('Failed: '+', '.join(failed)+'.' if failed else '')+'\n\n'
mut+='The kernel and fitted-edge mutations received the model table, the exact facet and plane tables and the app window-digit regression individually. The extra full engine/app sweep was limited to quadrature within the review timebox. Extra mass tests run on the app binary target; the package declares no lib target.\n\n'
cost=get('cost-section.md').replace('The two knob2 files', 'For all 39 per-file runs the head consumed 273.22 s, of which 14.87 s were in the new integral. Main consumed 292.20 s in the same driver. These isolated-process totals are separate from the volume-gate run. The two knob2 files').replace('All 19 are shown below','The table shows all 20 first-layer rows, including the reverted row')
pillow_u=[]
for mode in ['head','main']:
 pp=o/'windows'/mode/'pillow.ui'
 if pp.exists():
  result=re.search(r'mm, volume ([0-9.]+) mm3',pp.read_text())
  if result:pillow_u.append(mode+' '+result[1])
pillow_note='The pillow ranking compares the gate against its nominal design dimensions. For the 120-mm base in pillow-v1 the same integral gives **191555.397850276** and head is nearer. Requesting the kernel’s 1e−9 integral still gave **215555.397889456** for the main pillow, so tightening the kernel’s integration does not reproduce the nominal hand figure. See `pillow-kernel-tight.tsv`.'
if len(pillow_u)==2:pillow_note+=' The actual pillow windows read '+', '.join(pillow_u)+' mm³. See `pillow-windows.log`.'
cost=cost.replace('The first layer changed 20 file rows.',pillow_note+'\n\nThe first layer changed 20 file rows.')
report=front+get('matrix-section.md')+ac+get('designer-section.md')+get('history-oracle-section.md')+part3+atk+mut+cost+get('limits-section.md')
if (o/'cleanup.log').exists():report+='\n'+get('cleanup.log')+'\n'
if (o/'clock-final.txt').exists():report+='\n'+get('clock-final.txt')+'\n'
reasons=collections.defaultdict(list)
for name,i,exact,k,w,err,v,m,raw,why,f,d in data():
 if not exact:
  if why.startswith('Some("'):why=why[6:-2]
  reasons[why].append(name)
refusals='### Why each remaining root used triangles or refused\n\n| Runtime reason | Saved configurations |\n| --- | --- |\n'+'\n'.join('| '+why+' | '+', '.join(names)+' |' for why,names in sorted(reasons.items()))+'\n\n'
report=report.replace('### Additional surface area and centre checks',refusals+'### Additional surface area and centre checks')
report=report.replace('The kernel is nearer on the saved dimensions; both current results are inside the head bound.', 'The kernel is nearer to the saved-dimension reference. Both current results are inside the head bound.')
p=o/'review-w.new';p.write_text(report);p.replace(o/'review-w.md')
for target in re.findall(r'\]\(([^)]+)\)',report):
 if not target.startswith('http'):assert (o/target).is_file(),target
