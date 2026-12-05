from partial_build import *
def picked():
    for tool in ('Linear Pattern','Circular Pattern','Mirror'):
        for last in ('shift','undo'):
            tag=tool.replace(' ','')+'-live-'+last;p=fixture(tag,base())
            with opened(p,tag) as w:
                w.pressp('Hole 1');w.exact();w.key('Escape')
                if last=='undo':w.press('Sphere');w.key('Escape')
                w.press(tool);w.pressp('Hole 1')
                print(tag,'MID',four(w,tag))
                if last=='undo':w.press('Undo');print('UNDO',w.status());w.press('Delete')
                else:w.key('Delete','shift=1')
                print('DELETE',w.status(),'SAVED',names(w))
def edges():
    tag='extra-edge';p=WORK/(tag+'.solid');shutil.copy(WORK/'partial-author.solid',p)
    with opened(p,tag) as w:
        w.press('Top');w.press('Fit');w.pressp('Fillet 1');print('BEFORE',w.exact());w.press('Edges')
        w.until('editable exact body',lambda:'Click an edge to add' in (w.status() or '') or 'Picked: 1 edge' in w.ui())
        viewat(w,20,4);print('PICK',w.status(),w.texts('edge'))
        w.press('Finish');w.settled();print('AFTER',w.status(),w.exact())
        print('SAVED',next(i['fillet'] for i in w.save()['items'] if 'fillet' in i))
if __name__=='__main__':picked();edges()

