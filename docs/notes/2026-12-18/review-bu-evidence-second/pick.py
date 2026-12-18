from window import *
def act(d):
 def press(label):d['click'](d['wait'](lambda:d['button'](label),label))
 def shot(label):
  print(label,{k:v for k,v in d['fields']().items() if v and ('mm' in v or 'face' in v or k=='status')},flush=True)
  (d['folder']/(label+'.json')).write_text((d['folder']/'last.json').read_text())
 press('Top');press('Fit')
 d['rc']('grab','out='+str(d['folder']/'top.png'))
 d['rc']('click','x=710','y=565','wait=1');shot('face')
 press('Measure');d['rc']('click','x=710','y=565','wait=1');shot('measure1')
 press('Front');d['rc']('click','x=710','y=565','wait=1');shot('measure2')
f=p/'parts/Face.solid';a=json.load(open(p/'parts/flat-1-ch.solid'));a['items'][-1]['chamfer']['size']=5
if not f.exists():f.write_text(json.dumps(a))
go(sys.argv[1]+':'+sys.argv[3]+':Face@'+sys.argv[2],act)
