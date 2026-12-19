from window import *
src=D/('results-'+rev)/'Whole-plate-Chamfer.solid.unchecked'
path=D/(rev+'-pure.solid.unchecked')
shutil.copyfile(src,path)
with window('pure',path):
 press('Linear Pattern 1')
 volume(201536.,'initial')
 print(rc('ui','act','q=role=check_box name="Whole body"','toggle','wait=1'))
 wait('check_box "Whole body" off')
 volume(101536.,'after')
 row='Chamfer 1'+(' (failed)' if rev=='eed457b2' else '')
 press(row)
 volume(101536. if rev=='eed457b2' else 101523.5,'chamfer')
 save(path)
