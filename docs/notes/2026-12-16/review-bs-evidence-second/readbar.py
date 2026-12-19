from driver import *
for d in sorted((R/'w').glob(sys.argv[1]+'*')):
    for f in sorted(d.glob('*.json')):
        if sys.argv[2:] and f.stem not in sys.argv[2:]:continue
        nodes=json.loads(f.read_bytes())
        b=' | '.join(n.get('name') or n.get('text') or n.get('value') or '' for n in nodes if n['role']=='static_text' and (n.get('path','').endswith('.status') or n.get('path','').endswith('sketch_status')))
        b=b.replace(str(d/'part.solid'),'<path>')
        b=re.sub(r'Sketch 3: The edge Extrude 1 edge .*?it should follow\.', '<notices>.',b)
        print(d.name.split()[0],f.stem,b)
