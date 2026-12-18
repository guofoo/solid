from window import *
tags=sorted(set(l.split('\t')[0].split('@')[0] for l in open(p.parent/'compared.tsv')))
for tag in tags:
 if not (p/'ui'/tag.replace(':','_')).exists():go(tag)
