from replay import *
with window('explore',source=base('marked',0)) as w:
    def ui_json():return w.rc('ui','json=1')
    wait(ui_json,lambda t:'Sketch 3' in t,'tree with sketch')
    act(w,'Sketch 3');act(w,'Edit Sketch')
    t=wait(ui_json,lambda t:'Length 1 = 12 mm' in t,'driving label')
    act(w,'Length 1 = 12 mm')
    t=wait(ui_json,lambda t:'"12"' in t,'value')
    (w.run/'all.json').write_text(t)
    print(t[:510])
    print(t[t.find('"12"')-124:t.find('"12"')+153])
