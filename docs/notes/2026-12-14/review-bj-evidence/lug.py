from window import *
import sys
version=sys.argv[1]
for tool in ['Fillet','Chamfer']:
    with window(version+'-branch-'+tool,parts/'branch.solid',version) as w:
        branch(w,tool)
        widths(w)
    with window(version+'-lug-'+tool,parts/'lug.solid',version) as w:
        lug_tool(w,tool)
        widths(w)
    if version=='trial':
        with window('instant-'+tool,parts/'lug.solid') as w:
            lug_tool(w,tool,True)
            w.press('Edges')
            drawn(w,'Fillet 1')
            w.snap('editing',True)
            w.click(469,456)
            w.snap('added',True)
            w.click(830,456)
            w.snap('removed')
            w.key('ReturnKey')
            drawn(w,'mm3')
            w.snap('edited',True)
            suppress(w)
            drawn(w,'mm3')
            w.snap('off')
            w.press('Use Pick')
            drawn(w,'Fillet 1')
            w.click(830,456)
            w.snap('use',True)
            w.press('Use Pick')
            drawn(w,'mm3')
            w.snap('repaired',True)
