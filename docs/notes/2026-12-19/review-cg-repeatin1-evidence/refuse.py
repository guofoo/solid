from window import *
path=D/'refused.solid.unchecked'
shutil.copyfile('eed457b2-fillet.solid.unchecked',path)
before=path.read_bytes()
with window('refused',path):
 press('Fillet 1');volume(102991.416,'before')
 press('Union 1');press('Linear Pattern')
 tree=snap('attempt')
 print('\n'.join(l for l in tree.splitlines() if 'repeat' in l.lower() or 'Pattern 2' in l))
 save(path)
 print('UNCHANGED',path.read_bytes()==before)
