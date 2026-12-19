from pathlib import Path
import os,subprocess as sp,sys
p=Path(os.environ['PROBE'])
os.environ['SECOND']=str(p)
os.environ['RECORDS']=os.environ['REPORT']
src=(Path(os.environ['BU'])/'compiler.py').read_text().replace("'libs.json'","'r3libs.json'").replace("'makepad_csg_math'","'makepad_csg_math','makepad_csg_graph'")
exec(src)
