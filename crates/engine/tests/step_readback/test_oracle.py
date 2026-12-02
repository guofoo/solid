"""A known box in world coordinates and corruptions that the read-back must catch."""
from pathlib import Path
import re
import sys

from check import measure
from part21 import File

path=Path(sys.argv[1])
db=File(path)
solid,=measure(db)
assert solid['name']=='Placed box' and solid['faces']==6
# 20 x 12 x 16 centred at (13,-7,11) and rotated 90 degrees around Z.
vertices={tuple(round(x,8) for x in db.vertex(i)) for i,r in db.entities.items() if 'VERTEX_POINT' in r}
assert vertices=={(x,y,z) for x in (7,19) for y in (-17,3) for z in (3,19)},vertices

def corrupt(which):
    db=File(path)
    _,shell=db.get(db.solids[0],'MANIFOLD_SOLID_BREP')
    faces=db.get(shell,'CLOSED_SHELL')[1]
    _,bounds,surface,_=db.get(faces[0],'ADVANCED_FACE')
    if which=='missing face':
        faces.pop()
    elif which=='reversed loop':
        row=db.entities[bounds[0]]['FACE_OUTER_BOUND']
        row[2]='.T.' if row[2]=='.F.' else '.F.'
    elif which=='off-surface boundary':
        _,axis=db.get(surface,'PLANE')
        _,origin,z,_=db.get(axis,'AXIS2_PLACEMENT_3D')
        pt=db.get(origin,'CARTESIAN_POINT')[1]
        pt[:]=[x+0.01*d for x,d in zip(pt,db.direction(z))]
    elif which=='off-curve vertex':
        _,pt=db.all('VERTEX_POINT')[0]
        db.get(pt,'CARTESIAN_POINT')[1][:]=[42.,21.,17.]
    measure(db)

for fault in ('missing face','reversed loop','off-surface boundary','off-curve vertex'):
    try: corrupt(fault)
    except AssertionError: pass
    else: raise AssertionError(f'unnoticed {fault}')

bad=path.with_suffix('.broken')
# Break the product link too: solid geometry alone cannot validate a STEP reference graph.
bad.write_text(path.read_text().replace("SHAPE_DEFINITION_REPRESENTATION(#","SHAPE_DEFINITION_REPRESENTATION(#999999"))
try: File(bad)
except AssertionError as e: assert 'dangling' in str(e),e
else: raise AssertionError('unnoticed dangling reference')

# A length uncertainty cannot refer to the representation's radians.
rad=next(i for i,r in db.entities.items() if 'PLANE_ANGLE_UNIT' in r)
bad.write_text(re.sub(r"(UNCERTAINTY_MEASURE_WITH_UNIT\(LENGTH_MEASURE\([^)]+\),)#\d+",
                      lambda m: m[1]+f"#{rad}",path.read_text()))
try: File(bad)
except AssertionError as e: assert 'uncertainty' in str(e),e
else: raise AssertionError('unnoticed angular length uncertainty')
