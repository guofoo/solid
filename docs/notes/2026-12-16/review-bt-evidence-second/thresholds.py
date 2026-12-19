from doors import *
P=Path(os.environ['PRIOR'])
def nearby(key,main=False):
 cases={'depth':(P/'hole/base.solid','Hole 1','param1',['39.9999996','40','40.0000004']),
 'gap':(P/'linear/created.solid','Linear Pattern 1','param1',['59.9999996','60','60.0000004']),
 'round':(shaft,'Revolve 1','param0',['359.9999996','360','360.0000004']),
 'draft':('plane','Extrude 1','param1',['0.0000009','-0.0000009','0']),
 'cone':('cone','Cone 1','param1',['0.0000009','0','9.9999996','10','10.0000004','-1']),
 'holes':(R/'minimumaxis/made.solid','Linear Pattern 1','param1',['0.0000996','0.0001','0.0001004','4.9999996','5','5.0000004'])}
 src,row,control,values=cases[key]
 if key=='depth':
  d=json.loads(src.read_bytes());d['items'][1]['hole']['at']['point'][1]=0;d['items'][1]['pick_names'][0]['anchor'][1]=0
  src=R/'depth.solid';src.write_text(json.dumps(d))
 with window('near'+key,src,1320,main)as w:
  w.row(row);w.snap('first')
  if key=='cone':w.edit('param0','10','radius');w.edit('param2','20','height')
  if key=='gap':w.edit('param2','2','two')
  for i,v in enumerate(values):
   tag='v'+str(i);w.type_field(control,v);w.snap(tag)
   b=w.save(tag);w.snap('saved'+tag)
   item=next(i for i in json.loads(b)['items']if i['name']==row)
   print('NEAR',key,main,v,read(w,control),str({k:item[k] for k in ['shape','pattern','extrude','revolve','hole']if k in item})[:240])
   if key in ('gap','depth'):
    w.press('Back' if key=='depth' else 'Top');w.press('Fit');w.quiet();w.frame(tag)
    mid(w);w.snap('pick'+tag)
    w.key('Escape');w.row(row)
  for act in ['Undo','Redo','Measure']:
   w.press(act);w.snap(act)
def longcreation(width):
 with window('longcreation'+str(width),BOX,width) as w:
  w.row('Box 1');w.edit('pos_x','100','move');source='Upper bracket '+('W'*135)+' end'
  w.edit('name',source,'named');w.key('Escape');w.press('Circular Pattern');w.row(source)
  w.type_field('feature_pick_value','359.9999996');w.quiet();w.type_field('feature_pick_count','3');w.quiet();w.press('Y axis')
  w.snap('created');w.frame('created');print('CREATED',width,w.status(),json.loads(w.save('created'))['items'][-1].get('pattern'))
if __name__=='__main__':batch([(nearby,(key,)) for key in ['depth','gap','draft','cone','round','holes']]+[(longcreation,(w,)) for w in [483,600,760,1320]])
