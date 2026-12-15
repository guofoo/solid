from loss import *
import ui,bh
bh.b=r/"trace"
ui.b=r/'trace'
for history in ['Undo','Redo']:
    for delayed in (False,True):probe('trace',history,'Line','click',delayed)
