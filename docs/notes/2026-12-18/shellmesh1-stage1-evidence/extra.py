from data import *
import shutil
e='box_3K4000T0.05 box_3K4000T0.057 box_3K1T0.11 flat_2K4000T1.0 flat_2K4000T2.0 flat_2K47T0.15 flat_2K47T0.49 box_3K416667T0.055 box_3K416667T0.06 box_3K416667T0.1 flat_3K4000T1.0 flat_3K4000T2.0 flat_3K4000T3.5 flat_3K4000T0.057'.split()
for n in e:
 f=n+'.solid';shutil.copyfile(P.parent/'review-aboutdigits1/r3/parts'/f,P/'parts'/f);print(n,2 if n.startswith('box') else 5)
