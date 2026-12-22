from pathlib import Path
import sys,os
p=Path(os.environ['S']);s=p.read_text();n=sys.argv[1]
if n=='5':
 i=s.index('    let d_round =',s.index('fn plane_face_within('));j=s.index('    tilt + 2.0',i)
 s=s[:i]+'''    let d_round = 128.0 * UNIT_ROUND * (p_mid.length() + origin.length() + wall.abs() + reach);
'''+s[j:]
if n=='8':s=s.replace('!(budget_d > 0.0 && budget_a > 0.0 && budget_a <= ANGLE)','budget_d <= 0.0 || budget_a <= 0.0 || budget_a >= 0.5')
if n=='9':s=s.replace('+ base_turn\n','+ 0.0\n')
assert s!=p.read_text()
p.write_text(s)
