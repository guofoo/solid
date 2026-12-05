from window import *
rc('ui','act','q=role=check_box name="Marks"','toggle','wait=1')
press('Pick');press('Tangent')
for (x,y),(cx,cy) in [((40,12.5),(-15,0)),((40,12.5),(90,0)),((40,-12.5),(-15,0)),((40,-12.5),(90,0))]:
    point(x,y);point(cx,cy);status()
press('Pick');point(0,0);point(80,0,True);press('Dimension');status()
snap("blank-dimension")
save("blank.solid","blank-pretrim")
