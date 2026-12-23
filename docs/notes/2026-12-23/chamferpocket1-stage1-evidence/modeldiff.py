import sys,ast,difflib
for p in sys.argv[1:]:
 l=[ast.literal_eval(line.split(': ',1)[1]).splitlines() for line in open(p) if 'wall | finish mm' in line and line.strip().startswith(('left:', 'right:'))]
 if len(l)==2:
  print('\n'.join(difflib.unified_diff(l[1],l[0],n=0)))
