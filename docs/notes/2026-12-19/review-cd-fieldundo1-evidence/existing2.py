from extra import *
for label in ['noop','refusal','away','changed']:
 with window('existing-'+label,FIX/'length.solid') as w:
    w.row('Sketch 1');w.press('Edit Sketch');w.quiet();w.press('Circle');w.quiet();w.click(970,397);w.click(1010,397);w.quiet();w.key('Escape');w.quiet();w.click(1010,397);w.quiet()
    w.press('Sketch Row');w.quiet();w.clickfield('copy_count');w.replace('copy_count','3');w.press('Apply Row');w.quiet();w.save('one');w.click(1010,397);w.quiet()
    k='copy_count';print(label,w.status(),[(f['path'].split('.')[-1],f['value']) for f in w.fields()])
    def apply():
        x,y,a,b=w.find_button('Apply Row')['bounds'];w.click(int(x+a/2),int(y+b/2));w.quiet()
    w.clickfield(k);w.replace(k,'4')
    if label!='changed':w.replace(k,'1' if label=='refusal' else '3')
    if label=='away':w.clickfield('copy_spacing');w.quiet()
    else:apply()
    print('exit',w.status(),w.read(k),focus(w,k))
    if not focus(w,k):w.clickfield(k)
    assert focus(w,k);w.undo();print('Z',w.read(k))
    apply();print('again',w.status());print('saved',json.loads(w.save('result'))['items'][0]['sketch']['patterns'][0]['count'])
