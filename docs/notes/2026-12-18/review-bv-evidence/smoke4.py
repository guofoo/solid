from bv import *
import os
with window('smoke4', FIX/'x12.solid') as w:
    w.row('Box 1')
    m0=os.stat(w.doc).st_mtime_ns
    w.save('a'); m1=os.stat(w.doc).st_mtime_ns
    w.save('b'); m2=os.stat(w.doc).st_mtime_ns
    print('MTIMES', m0, m1, m2, m1!=m0, m2!=m1)
