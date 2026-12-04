from pathlib import Path
import os,sys,re,shutil
o=Path(os.environ['O'])/'i3window';sys.argv=[sys.argv[0],str(Path.cwd()),str(o)];exec(compile(Path('demos/lib/v034-revolve-cut.py').read_text().split('shaft =')[0],'actual release windows','exec'))
p=o/'split-readout.solid';shutil.copy2(o/'turn-split.solid',p)
with opened(p,'split-readout') as w:
 selected(w,'Cut 1');exact_volume(w,17190.795);print('EXACT SPLIT',[x.strip() for x in w.ui().splitlines() if 'volume ' in x or re.search(r'button "(Cut|Part [0-9]|Revolve [0-9]|Sketch [0-9])',x)],flush=True)
p=o/'row-name-release.solid';shutil.copy2(o/'turn-shaft.solid',p)
with opened(p,'name-release') as w:
 w.press('Part 1');print('HEADING',[(x.strip()) for x in w.ui().splitlines() if 'text_field' in x][:3],flush=True)
 w.field(0,'Part 1');w.enter(0,'Part 2');w.expect('button "Part 2"');w.press('Cylinder')
 w.expect('Cylinder 1');print('ADDED',[x.strip() for x in w.ui().splitlines() if 'button "Part 2"' in x or 'button "Cylinder 1"' in x],flush=True)
 w.press('Save');w.expect('Saved '+str(p));w.press('Undo');print('UNDO ROWS',w.ui().count('button "Part 2"'),flush=True);w.press('Redo');print('REDO ROWS',w.ui().count('button "Part 2"'),flush=True)
with opened(p,'name-return') as w:
 print('REOPEN ROWS',w.ui().count('button "Part 2"'),flush=True)
