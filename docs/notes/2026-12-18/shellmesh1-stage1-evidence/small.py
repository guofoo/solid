from data import *
import shutil
for n in 'flat_2K1T0.05 flat_2K47T1.0 flat_2K47T2.0 flat_2K47T3.5 flat_3K1T0.49'.split():
 f=n+'.solid';shutil.copyfile(P.parent/'review-aboutdigits1/r3/parts'/f,P/'parts'/f);print(n,5)
