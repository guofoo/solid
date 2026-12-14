from inventory import *
for name,steps in [
    ('point','619,528 ready 792,528'),
    ('drag','mouse,move,619,528 mouse,down,619,528 mouse,move,636,537 mouse,up,636,537'),
    ('snap','mouse,move,619,528 mouse,down,619,528 mouse,move,650,490 mouse,up,650,490'),
    ('dim','Dimension 520,527 500,680'),
    ('label','822,581 ready 822,581'),
    ('field','619,528'),
    ('fix','619,528 Fix'),
    ('line','Line 500,680 530,680'),
    ('fillet','619,528 Sketch_Fillet'),
    ('width','566,527 ready 566,527'),
    ('reference','ready 822,581'),
    ('copy','566,527 Sketch_Row'),
]:
    sys.argv[3:]=steps.split()
    try:exercise('inv-'+name,'marked',probe)
    except Exception:traceback.print_exc()
