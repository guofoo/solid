from replay import reader,E,S
import json
for form in ['side','sideInstance','top','end','cap','endOfEdge']:
    src={'side':'old','sideInstance':'patternfilletinitial','endOfEdge':'again'}.get(form,'cap')
    a=json.loads((S/(src+'.solid')).read_text())
    n=a['items'][-1]['pick_names'][0]
    if form=='sideInstance':
        for f in n['faces']:f['parents']=[p for p in f['parents'] if p['role']!='section']
    elif form=='endOfEdge':
        for faces in n['ends']:
            for f in faces:
                if f['item']==3:f.pop('parents',None)
    elif form!='side':
        n['faces'][0].pop('parents',None)
        n['faces'][0]['role']='section cap' if form=='cap' else form
    t='Fillet' if form.startswith('side') else ('Chamfer' if form=='endOfEdge' else 'Hole')
    source=E/(form+'Legacy.solid')
    source.write_text(json.dumps(a))
    results=[reader(source,form+ver,t,ver=='V344') for ver in ['V344','Trial']]
    equal=(E/(form+'V344')/'part.solid').read_bytes()==(E/(form+'Trial')/'part.solid').read_bytes()
    print('LEGACY',form,results[0][1],results[1][1],'matching bytes',equal,'warnings',['uses its stored point' in q[2] for q in results])
