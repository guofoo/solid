import csv,os
from pathlib import Path
r=Path(os.environ['R'])
def code(v):
 if not v or v=='—':return '–'
 if v=='Reference plane':return 'P'
 v=v.split(': ')[-1].split(' is gone')[0].removeprefix('Sketch on ')
 for side,key in [('top','T'),('bottom','B')]:
  for pattern,suffix in [('', ''),(', the copy of Mirror 1','M'),(', copy 2 of Linear Pattern 1','L')]:
   for removed,mark in [('', ''),(' (removed)','*')]:
    if v=='the '+side+' of Box 1'+pattern+removed:return key+suffix+mark
 raise ValueError(v)
with (r/'measurement.tsv').open() as f, (r/'ui-final/read.tsv').open() as g:
 for row in [*csv.DictReader(f,delimiter='\t'),*csv.DictReader(g,delimiter='\t')]:
  if row['step']=='pick': print('| '+row['build'].split('_')[0]+' '+row['case'],end='')
  print(' | '+' '.join(code(row[key]) for key in ['stored','disk','heading','detail']),end='')
  if row['step']=='reopen':print(' |')
