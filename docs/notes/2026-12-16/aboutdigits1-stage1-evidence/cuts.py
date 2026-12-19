import json,pathlib
p=pathlib.Path(__file__).parent
for f in (p/'parts').glob('[FR]??cut.solid'):
 d=json.load(open(f));d['items'][-1]['position']=[0.,0.,0.];f.write_text(json.dumps(d));print(f)
