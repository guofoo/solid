import sys, json; sys.path.insert(0, '.')
from d import *
SQ = [(30,10),(50,20),(30,30),(10,20)]
CAP = [(30,14),(56,20),(30,26),(4,20)]
def base(shape, tool):
    if shape == 'line':
        draw('Line', (10,10),(50,10),(50,30),(10,30),'return'); ps = SQ
    elif shape == 'slot':
        draw('Slot', (10,20),(50,20),(50,26)); ps = CAP
    elif shape == 'rect':
        draw('Rectangle', (10,10),(50,30)); ps = SQ
    if tool == 'offset': pick(*ps); size_put('5'); press('Offset')
    elif tool == 'mirror': draw('Centreline',(0,0),(0,60)); pick(*ps,(0,45)); press('Sketch Mirror')
    elif tool == 'row': pick(*ps); size_put('2, 45, Y'); press('Sketch Row')
    elif tool == 'ring': pick(*ps,(0,0)); size_put('2'); press('Sketch Ring')
    elif tool == 'fillet': pick((50,30)); size_put('5'); press('Sketch Fillet')
    settle()
    print('  after', tool, ':', status(), flush=True)
def size_put(v): put(fields()[0][0], v, enter=False)
CASES = {
 # name: shape, tool, side picked (plane coords), dimension value
 'offset-line-copy': ('line','offset',(30,5),70),
 'offset-slot-seed': ('slot','offset',(30,14),60),
 'mirror-line-seed': ('line','mirror',(30,10),60),
 'mirror-slot-copy': ('slot','mirror',(-30,14),60),
 'row-line-copy':    ('line','row',(30,55),60),
 'row-slot-seed':    ('slot','row',(30,14),60),
 'ring-line-seed':   ('line','ring',(30,10),60),
 'ring-slot-copy':   ('slot','ring',(-30,-14),60),
 'fillet-54':        ('rect','fillet',(30,10),54),
 'fillet-60':        ('rect','fillet',(30,10),60),
}
def dim_route(name, shape, tool, side, value):
    with window(name+'-dim'):
        base(shape, tool); pick(side); s0 = save('start')
        corners0 = full(field('Corners'))
        press('Dimension'); settle()
        n = fields()[-1][0]; put(n, value)
        bar = status(); d = save('dim')
        pick(side); c = full(field('Corners'))
        print('  dim', name, '| before', corners0, '| after', c, '|', bar, flush=True)
        return c
def corners_route(name, shape, tool, side, tuple_):
    with window(name+'-cor'):
        base(shape, tool); pick(side); save('start')
        n = field('Corners'); before = full(n)
        bars = []
        for i in (1,2,3):
            n = field('Corners'); put(n, tuple_)
            bars.append(status()); save('r%d' % i)
            bars.append('field=' + full(field('Corners')))
        press('Undo'); settle(); bars.append('undo: ' + status()); save('undo')
        print('  cor', name, '| before', before, '|', bars, flush=True)
if __name__ == "__main__":
    for name in sys.argv[1:] or CASES:
      shape, tool, side, value = CASES[name]
      print(name, flush=True)
      try:
          t = dim_route(name, shape, tool, side, value)
          corners_route(name, shape, tool, side, t)
      except Exception as e:
          print('  ERROR', name, repr(e)[:600], flush=True)
