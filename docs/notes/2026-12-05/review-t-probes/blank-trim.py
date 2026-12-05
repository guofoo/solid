from window import *
press('Distance 1 = 80.31 mm');field(2,'80');status()
save('blank.solid','blank-before')
press('Trim');point(15,0);status();snap('blank-trim1');save('blank.solid','blank-one')
press('Undo');status();save('blank.solid','blank-u1')
press('Redo');status();save('blank.solid','blank-r1')
press('Undo');status();save('blank.solid','blank-u2')
press('Redo');press('Trim');point(70,0);status();snap('blank-trim2');save('blank.solid','blank-two')
quit()
