from window import *
path=D/'whole.solid.unchecked'
shutil.copyfile(D/('results-'+rev)/'pre-whole.solid.unchecked',path)
with window('whole',path):
 press('Chamfer 1');volume(6397.5,'before')
 press('Extrude 1');press('Linear Pattern');wait('button "Linear Pattern 1"')
 volume(19200.,'insert');press('Chamfer 1');volume(19197.5,'after');save(path)
