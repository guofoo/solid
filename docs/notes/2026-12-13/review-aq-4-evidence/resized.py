exec((__import__('pathlib').Path(__file__).parent/'more.py').read_text().split('for k in sys.argv')[0])
for p in ['old','new']:
 for s in ['old','new']:
  recheck(p,'wider-'+s,r/'windows'/(s+'-from-projection')/'from-projection.solid','Union 1')
