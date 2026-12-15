from fixtures import *
from cclass import *
import inspect
for count in [3]:
 tag=str(count)
 save(sketch(fail(simple(),count),'mixed'),'matched'+tag)
 source=inspect.getsource(ordinary).replace('C-plain','C-'+tag+'fail').replace('C-long','C-'+tag+'lng').replace('plainmixed','matched'+tag)
 exec(source)
 ordinary()
