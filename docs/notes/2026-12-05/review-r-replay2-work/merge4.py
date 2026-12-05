from merge2 import *
def face_row(order,name='Hole 3'):
    tag='m-face-row-'+order+('' if name=='Hole 3' else '-row5')
    with opened(start(tag),tag) as w:
        w.settled(); w.press('Top'); w.press('Fit'); x,y,ww,hh=w.canvas(); fx,fy=x+ww//2+int(ww*.25),y+hh//2+int(hh*.1)
        if order=='row-first':
            w.pressp(name); state(w,tag,name+' selected'); w.click(fx,fy,shift=True); state(w,tag,'+ face (shift-click)')
        else:
            w.click(fx,fy); state(w,tag,'face clicked'); rr(w,'Hole 3',True); state(w,tag,'+ Hole 3 (shift)')
        w.press('Linear Pattern'); state(w,tag,'Linear Pattern open')
        print('   fields',[x[1] for x in fields(w.ui())][:6],flush=True)
        w.key('Escape'); w.settled(); state(w,tag,'after Escape')
        d=saved(w); print('   last item',{k:v for k,v in d['items'][-1].items() if k in ('name','pattern')},flush=True)
def delete_cancel():
    tag='m-delete-cancel'
    with opened(start(tag),tag) as w:
        w.settled(); w.pressp('Row 5'); w.press('Circular Pattern'); w.until('built',lambda:'Building' not in (w.status() or '')); state(w,tag,'Circular Pattern open'); w.key('Escape'); w.settled(); state(w,tag,'after Escape')
        w.pressp('Row 5'); state(w,tag,'Row 5 selected'); w.press('Circular Pattern'); state(w,tag,'Circular Pattern open again')
        w.press('Delete'); state(w,tag,'Delete'); print('   buttons',[b for b in w.buttons() if b in ('Cancel','Delete','Keep','Delete All','Remove')],w.texts('delete','depend','remove')[:4],flush=True)
        if 'Cancel' in w.buttons(): w.press('Cancel'); state(w,tag,'Cancel')
        w.key('Escape'); state(w,tag,'Escape')
        w.pressp('Row 5'); state(w,tag,'Row 5 selected'); w.press('Delete'); state(w,tag,'Delete on Row 5'); print('   buttons',[b for b in w.buttons() if b in ('Cancel','Delete','Keep','Delete All','Remove')],flush=True)
        if 'Cancel' in w.buttons(): w.press('Cancel'); state(w,tag,'Cancel')
        print('   saved items',[i['name'] for i in saved(w)['items']],flush=True)
def tool_settled():
    tag='m-tool-settled'
    with opened(start(tag),tag) as w:
        w.settled(); w.pressp('Row 5'); w.press('Circular Pattern'); w.settled(); state(w,tag,'Circular Pattern open, settled')
        w.press('Fillet'); state(w,tag,'Fillet pressed'); w.key('Escape'); state(w,tag,'Escape'); w.key('Escape'); state(w,tag,'Escape again')
if __name__=='__main__':
    for a in sys.argv[1:]:
        wrap({'row-first':lambda:face_row('row-first'),'face-first':lambda:face_row('face-first'),'row5-first':lambda:face_row('row-first','Row 5'),'delete':delete_cancel,'tool':tool_settled}[a])
