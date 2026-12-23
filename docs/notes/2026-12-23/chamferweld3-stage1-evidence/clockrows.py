from pathlib import Path
import csv
d=Path(__file__).parent
for stamp,name,exitcode,seconds,count in csv.reader((d/'runs.tsv').open(),delimiter='\t'):
 print(stamp[11:19],name,exitcode,seconds,count.replace('volumes: 39 bodies compared, 0 not compared, all as recorded','39 matched'))
