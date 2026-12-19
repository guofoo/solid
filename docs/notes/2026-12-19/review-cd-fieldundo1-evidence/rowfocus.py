from extra import *
for way in ['mouse','act']:
 with window('rowfocus-'+way,FIX/'length.solid') as w:
    w.row('Sketch 1');w.press('Edit Sketch');w.quiet();w.press('Circle');w.quiet();w.click(970,397);w.click(1010,397);w.quiet();w.key('Escape');w.quiet();w.click(1010,397);w.quiet()
    w.press('Sketch Row');w.quiet();k='copy_direction';w.rc('ui','act','node='+w.field(k)['id'],'focus','wait=1');assert focus(w,k);w.replace(k,'Q')
    def apply():
        if way=='act':w.press('Apply Row')
        else:
            x,y,a,b=w.find_button('Apply Row')['bounds'];w.click(int(x+a/2),int(y+b/2))
        w.quiet()
    apply();print(way,'refused',w.status(),w.read(k),focus(w,k))
    if not focus(w,k):w.rc('ui','act','node='+w.field(k)['id'],'focus','wait=1');assert focus(w,k)
    w.undo();print('Z',w.read(k));w.redo();print('R',w.read(k));w.undo()
    if w.read(k)!='X':w.replace(k,'X')
    k='copy_count';w.clickfield(k);w.replace(k,'3');apply();print('applied',w.status());w.click(1010,397);w.quiet();w.clickfield(k);print('back',w.read(k));w.undo();print('Z',w.read(k));apply();print('applied again',w.status());print('saved',json.loads(w.save('result'))['items'][0]['sketch'].get('patterns'))
