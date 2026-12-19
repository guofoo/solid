from drive import *
def focus(w,key):
 n=next(f for f in w.fields() if f['path'].endswith(key))
 x,y,a,b=n['bounds'];w.click(int(x+a/2),int(y+b/2));w.key('ReturnKey')
 for j in range(4):w.key('Tab')
 w.quiet()
def still():
 with window('still',R/'built/made.solid') as w:
  w.row('Sketch 1');w.press('Edit Sketch');w.quiet();w.press('Fit');w.quiet();w.click(630,420);w.quiet()
  w.edit('param2','4.12345678','edit',False);a=w.save('pre');focus(w,'param2')
  w.snap('tab');w.press('Finish Sketch');w.quiet();b=w.save('post')
  print('equal',a==b,json.loads(b)['items'][-1]['sketch']['points'])
  assert a==b
def near():
 with window('near',BOX) as w:
  w.row('Box 1')
  for k,x in [('pos_x','1.12345612'),('pos_y','1.12345624')]:w.edit(k,x,k,False)
  a=w.save('a');focus(w,'pos_x');w.snap('tab');b=w.save('b')
  print('equal',a==b,json.loads(b)['items'][0]['position']);assert a==b
  w.edit('pos_x','1.12345633','changed')
  print(json.loads(w.doc.read_bytes())['items'][0]['position'])
if __name__=='__main__':batch([(still,()),(near,())])
