from fu import *
for kind in ('angle','posx','hole','length','diameter'):
 for route in ('Return','Tab','Click','CmdS'):
    try: cell(kind,route,'undo1')
    except Exception: traceback.print_exc()
