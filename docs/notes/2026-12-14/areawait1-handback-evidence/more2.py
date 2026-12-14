from inventory import *
for name,steps in [
    ('point2','619,528 ready 791,528'),
    ('drag2','mouse,down,619,528 mouse,move,625,535 mouse,move,636,537 mouse,up,636,537'),
    ('snap2','mouse,down,619,528 mouse,move,625,535 mouse,move,650,490 mouse,up,650,490'),
    ('axis','Dimension 619,528 650,675 683,679'),
    ('field2','619,528 field,-5,-6'),
    ('draw','Point 536,685'),
    ('copy2','566,527 Sketch_Row Apply_Row'),
    ('length','Dimension 619,528 335,528'),
    ('convert','Convert'),
]:
    sys.argv[3:]=steps.split()
    try:exercise('inv-'+name,'marked',probe)
    except Exception:traceback.print_exc()
