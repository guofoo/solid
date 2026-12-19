from support import *
with win(make('empty',dict(format='solid-document',version=13,units='mm',next_id=1,items=[])),'made-stock') as w:
 w.press('Box');w.focus('Box 1','stock')
 getfield(w,'pos_y','-40');w.focus('Box 1','shifted');w.write('box')
 w.press('Mirror','Top plane');w.stable();w.show('mirror')
 w.focus('Mirror 1','pattern');z=w.write('ready')
support('made',z)
