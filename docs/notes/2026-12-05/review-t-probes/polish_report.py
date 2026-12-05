from pathlib import Path
import re
o=Path(__file__).resolve().parents[1]
p=o/'review-t.md'
s=p.read_text()
indexes={'1':1,'1a':2,'2':3,'2a':4,'3':5,'3a':6,'4':7,'5':8,'6':9,'7':10,'8':11,'9':12,'10':13}
def label(m):return f'{indexes[m[1] or m[2]]}. **CONFIRMED'
s=re.sub(r'(?m)^(?:(\d+)\. \*\*|\*\*(\d+a)\. )CONFIRMED',label,s)
def rename(m):
    word,i,j=m.groups()
    return word+' '+str(indexes[i])+((' and '+str(indexes[j])) if j else '')
s=re.sub(r'\b([Ff]indings?) (\d+a?)(?:[–-](\d+a?))?',rename,s)
s=s.replace('CONFIRMED — wrong Trim feedback.','CONFIRMED — wrong behaviour (Trim feedback).')
s=s.replace('Summed completed test summaries, passed / failed / ignored: **723 / 0 / 4**.','**723 passed, zero failed, four ignored.**')
s=s.replace('Demo gate exit **0**. demos: 34 passed, 0 did not.','The demo gate returned **0** and reported **34 passed, 0 did not**.')
s=s.replace('The full model suite ran on the unmodified branch.','The full model suite ran on the reviewed branch without fault injection.')
s=s.replace('The release binaries reproduced both behaviours of main.','I checked the same two clicks with the supplied main binary.')
s=s.replace('## 1. Independent hidden-window replay', 'The five-point ruling fails on finite-curve meetings (finding 5), retained design intent (7–10), closure at the saved lever’s right joints (6), receipt wording or visibility (12–13), and freedom or redundancy (4 and 11).\n\n## 1. Independent hidden-window replay')
p.write_text(s)

