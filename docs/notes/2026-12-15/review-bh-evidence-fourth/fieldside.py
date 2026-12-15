from replay import *
def write(w,old,new):return w.write(old,new)
def driver(w,old="12",new="14"):
    act(w,"Length 1 = "+old+" mm")
    return w.write(old,new)
