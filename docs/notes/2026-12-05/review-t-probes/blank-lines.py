from window import *
press("Sketch Top")
press("Circle"); point(0,0); field(0,"30")
press("Circle"); point(80,0); field(0,"20")
status()
press("Line"); point(1,15); point(81,10); key("Escape")
press("Line"); point(1,-15); point(81,-10); key("Escape")
status(); snap("blank-lines"); save("blank.solid","blank-lines")

