"""Test-only Part 21 reader. References retain their identity, including seam edges."""
import re
from functools import lru_cache

TOK = re.compile(r"""\s*(?:('(?:''|[^'])*')|(\#[0-9]+)|([+-]?(?:\d+\.\d*|\.\d+|\d+)(?:[Ee][+-]?\d+)?)|(\.[A-Z_]+\.)|([A-Z_][A-Z_0-9]*)|([(),*$]))""")
class Ref(int):
    pass

def args(text):
    pos = 0
    def token():
        nonlocal pos
        m = TOK.match(text, pos)
        if not m:
            raise ValueError(f"unexpected STEP token in {text[pos:pos+60]}")
        pos = m.end()
        return m
    def value(m):
        s=m.group(m.lastindex)
        if s=='(':
            vs=[]
            if text[pos:].lstrip().startswith(')'):
                token()
                return vs
            while True:
                vs.append(value(token()))
                t=token()[6]
                if t==')': return vs
                assert t==','
        if m[1]:
            def decode(m):
                if m[1] is None: return chr(92)
                width=4 if m[1]=='2' else 8
                return ''.join(chr(int(m[2][i:i+width],16)) for i in range(0,len(m[2]),width))
            return re.sub(r'\\\\|\\X([24])\\([0-9A-F]+)\\X0\\',decode,s[1:-1].replace("''","'"))
        if m[2]: return Ref(s[1:])
        if m[3]: return float(s) if any(c in s for c in '.Ee') else int(s)
        if m[5]: return (s,value(token()))
        return s
    result={}
    while pos < len(text):
        key=token()[5]
        assert key and key not in result
        result[key]=value(token())
    return result

class File:
    def __init__(self,path):
        text=path.read_text('ascii')
        assert text.startswith('ISO-10303-21;') and text.rstrip().endswith('END-ISO-10303-21;')
        assert "FILE_SCHEMA(('AUTOMOTIVE_DESIGN'))" in text
        data=text.split('\nDATA;',1)[1].split('\nENDSEC;',1)[0]
        self.entities={}
        end=0
        for m in re.finditer(r"\s*#(\d+)\s*=\s*((?:'(?:''|[^'])*'|[^';])+);",data):
            assert not data[end:m.start()].strip(), "unparsed entity text"
            end=m.end()
            i=int(m[1]); assert i not in self.entities
            s=m[2].strip()
            self.entities[i]=args(s[1:-1] if s.startswith('(') else s)
        assert not data[end:].strip(), "unparsed data section"
        def check(x):
            if isinstance(x,Ref): assert x in self.entities, f'dangling #{x}'
            if isinstance(x,(tuple,list)):
                for y in x: check(y)
        for record in self.entities.values():
            for fields in record.values(): check(fields)
        shape,rep_id=self.all('SHAPE_DEFINITION_REPRESENTATION')[0]
        rep=self.get(rep_id,'ADVANCED_BREP_SHAPE_REPRESENTATION')
        product_def=self.get(shape,'PRODUCT_DEFINITION_SHAPE')[2]
        formation=self.get(product_def,'PRODUCT_DEFINITION')[2]
        product=self.get(formation,'PRODUCT_DEFINITION_FORMATION')[2]
        self.product=self.get(product,'PRODUCT')[0]
        self.solids=[i for i in rep[1] if 'AXIS2_PLACEMENT_3D' not in self.entities[i]]
        ctx=self.entities[rep[2]]
        units,=ctx['GLOBAL_UNIT_ASSIGNED_CONTEXT']
        assert any(self.entities[i].get('SI_UNIT')==['.MILLI.','.METRE.'] for i in units)
        assert any(self.entities[i].get('SI_UNIT')==['$','.RADIAN.'] for i in units)
        assert any(self.entities[i].get('SI_UNIT')==['$','.STERADIAN.'] for i in units)
        ids,=ctx['GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT']
        measure,unit,*_=self.get(ids[0],'UNCERTAINTY_MEASURE_WITH_UNIT')
        assert measure[0]=='LENGTH_MEASURE' and unit in units
        assert 'LENGTH_UNIT' in self.entities[unit] and self.get(unit,'SI_UNIT')==['.MILLI.','.METRE.'], 'uncertainty must be in millimetres'
        self.tol,=measure[1]
        assert 0<self.tol<=0.00001
    def all(self,k):
        return [e[k] for e in self.entities.values() if k in e]
    def get(self,i,k):
        return self.entities[i][k]
    @lru_cache(None)
    def point(self,i):
        return tuple(self.get(i,'CARTESIAN_POINT')[1])
    def vertex(self,i):
        return self.point(self.get(i,'VERTEX_POINT')[1])
    def direction(self,i):
        return tuple(self.get(i,'DIRECTION')[1])
