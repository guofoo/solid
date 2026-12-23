from pathlib import Path
p=Path(__file__).parent
source=(p/'cases.py').read_text()
source=source[:source.index("for op in ['C','F']:")]+'''for op in ['F']:
 for x in [-19,-18,-17,-16,-15,-14,-12,-10,-8,-6,-4,-2]:
  for k in [.1,.3,.5,.7,.8,.9,.95,.98,.99]:
   s=k*(20+x)/2
'''+source[source.index("   z=sqrt(400-x*x)"):]
source=source.replace("p/'cases'","p/'stressCases'").replace("p/'truth.tsv'","p/'stressTruth.tsv'").replace("cases['named']=cases['C-hole-L2-a45-b45-h12-s4']","")
exec(source)
