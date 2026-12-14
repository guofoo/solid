import os,re
from pathlib import Path
r=Path(os.environ['R'])
for name in ['head1','head2','head3','headcommands','headearly']:
    w=r/'windows'/name
    cmd=name.endswith('commands')
    def row(f,terms):
        t=(w/(f+'.txt')).read_text()
        out=[x for x in re.findall(r'(?:static_text|button) "([^"]+)"',t) if re.search(r'mm2|volume |^Line \d,|^Length \d|^Mass |freedom',x)]
        print(name,f,out,flush=True)
        for term in terms:assert term in t,(name,f,term)
    if 'early' in name:
        for f in ['select','release','built','sketch']:row(f,[])
        continue
    if cmd:
        row('9Dimension',['Dimension added (reference)','Length 1 = 45 mm (reference)'])
        row('30wait,volume 1620 mm3',['volume 1620 mm3'])
        row('34built',['volume 3600 mm3'])
    label='Length 1' if cmd else 'Length 2'
    row('38800,377' if cmd else 'select',[('Line 1' if cmd else 'Line 5')+', 100 mm',label+' = 100 mm (reference)','area 1200 mm2'])
    row('39Release Reference' if cmd else 'release',[label+' = 100 mm"','5 degrees of freedom'])
    row('built',['100 x 12 x 3 mm, volume 3600 mm3','area 3072 mm2','Mass 3.6 g'])
    row('42Sketch 1' if cmd else 'sketch',['area 1200 mm2'])
