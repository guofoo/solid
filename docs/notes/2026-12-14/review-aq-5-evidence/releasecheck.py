exec((__import__('pathlib').Path(__file__).parent/'common.py').read_text())
for z in ['old','new']:
 f=r/'windows'/(z+'-boss-direct')/'boss-direct.solid';ss=json.loads(f.read_text())['items'][1]['sketch']
 print('SOURCE',z,ss['points'],ss.get('part_curves'))
 for p in ['old','new']:recheck(p,'boss-from-'+z,f,'Union 1')
for k in ('ref','ref2','dist2','convert','tie'):
 for cmd in ('release','replace','type'):
  f=r/'windows'/f'old-{cmd}-{k}'/'changed-saved.solid'
  recheck('new','cross-'+cmd+'-'+k,f,'Union 1')
