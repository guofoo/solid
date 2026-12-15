from replay import *
for part,cases in [('marked',['label','line','point','dist','release']),('mixed',['point','line','dist','release']),('guide',['dia'])]:
    run(part,2,'control')
    for case in cases:run(part,2,case)
