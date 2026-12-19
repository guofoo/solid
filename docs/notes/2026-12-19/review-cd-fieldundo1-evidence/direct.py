from extra import *
for field,valid,invalid in [('copy_spacing','14.271','oops'),('copy_count','4','1')]:
 with window('direct-'+field,FIX/'length.solid') as w:
    w.row('Sketch 1');w.press('Edit Sketch');w.quiet();w.press('Circle');w.quiet();w.click(970,397);w.click(1010,397);w.quiet();w.key('Escape');w.quiet();w.click(1010,397);w.quiet()
    w.press('Sketch Row');w.quiet();k=field
    w.clickfield(k);assert focus(w,k)
    w.replace(k,valid);w.replace(k,invalid)
    def apply():
        x,y,a,b=w.find_button('Apply Row')['bounds'];w.click(int(x+a/2),int(y+b/2));w.quiet()
    apply();print(field,'refused',w.status(),w.read(k),focus(w,k),w.field(k)['states'])
    w.snap('refused')
    w.undo();w.quiet();print('immediate',w.status(),w.dirty(),[(f['path'].split('.')[-1],f['value']) for f in w.fields()]);w.redo();w.quiet();print('redo',w.status(),w.dirty());print('file',len(json.loads(w.save('result'))['items'][0]['sketch']['curves']));continue
    if not focus(w,k):w.clickfield(k)
    assert focus(w,k);w.undo();print('Z',w.read(k));w.snap('undo')
    apply();print('again',w.status())
    print('saved',json.loads(w.save('result'))['items'][0]['sketch'].get('patterns'))
