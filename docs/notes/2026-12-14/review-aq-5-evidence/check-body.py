exec((__import__('pathlib').Path(__file__).parent/'start-window.py').read_text().replace("and 'Sketch 1' in t","and ('Sketch 1' in t or 'damaged' in t or 'Could not open' in t)"))
def status(v,what):
 t=v.wait(lambda t:'Solving sketch' not in t and '11,949 ' in t,'answer to '+what)
 v.record(what,t)
 print(what,[s.strip()[:230] for s in t.splitlines() if '11,949 ' in s or 'closed outline' in s or 'mm3' in s or 'Extrude 1' in s],flush=True)
 return t
def f1c(platform):
 with Window(platform,'f1c-extrude',src('f1c')) as v:
  v.edit();v.press('Finish Sketch');status(v,'finish')
  v.press('Extrude');t=status(v,'extrude')
  if 'button "Extrude 1"' in t:
   v.press('Extrude 1')
   v.wait(lambda t:'checking exact geometry' not in t and 'building' not in t.lower(),'extrusion built')
   status(v,'body')
  v.frame('extrude')
  if 'button "Extrude 1"' in t:
   v.press('Save');status(v,'save')
   saved=v.path
  else:return
 with Window(platform,'f1c-body',saved) as v:
  t=status(v,'reopen')
  if 'button "Extrude 1"' in t:
   v.press('Extrude 1')
   v.wait(lambda t:'checking exact geometry' not in t and 'building' not in t.lower(),'reopened extrude')
   status(v,'final');v.frame('reopened')

def tiny(platform,digits):
 d=json.loads(src('zero').read_text());s=d['items'][0]['sketch']
 for key in ['points','curves','constraints','outlines']:s[key]=[]
 s['next_ids']=[1,1,1]
 source=r/'blank.solid'
 source.write_text(json.dumps(d))
 with Window(platform,'short-'+str(digits),source) as v:
  v.edit();v.press('Line');v.click(740,531);status(v,'start')
  value='0.'+'0'*(digits-1)+'1'
  v.field(0,value+' 0');status(v,'typed')
  v.rc('key','c=Escape','wait=1');status(v,'escape')
  v.press('Finish Sketch');t=status(v,'finish')
  if 'button "Finish Sketch"' in t:return
  v.press('Save');status(v,'save')
  s=json.loads(v.path.read_text())['items'][0]['sketch']
  print('STORED',value,s['points'],s['constraints'])
for op in sys.argv[2:]:
 if op=='f1c':f1c(sys.argv[1])
 else:tiny(sys.argv[1],int(op))
