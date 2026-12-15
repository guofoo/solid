from current_reverse import *
for build in sys.argv[1:]:
    for clock in ['remote','event']:
        for i in range(2 if build=='trial' else 1):
            for mode in ['control','near']:safely(build,mode,i,clock,'Undo',856)
