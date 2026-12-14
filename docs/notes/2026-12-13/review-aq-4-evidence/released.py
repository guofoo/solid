exec((__import__('pathlib').Path(__file__).parent/'more.py').read_text().split('for k in sys.argv')[0])
for p in ['old','new']:
 for s in ['old','new']:
  recheck(p,'released-'+s,r/'windows'/(s+'-rel-edge')/'rel-edge.solid','Union 1')
