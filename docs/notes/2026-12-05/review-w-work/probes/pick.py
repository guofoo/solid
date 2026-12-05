from pathlib import Path
import os,sys
o=Path(__file__).resolve().parents[1]
s=(o/'probes/window.py').read_text()
needle="   if os.getenv('W_SAVE'):"
extra="""   for command in ['Select','Fit']:
    rc('ui','act','q=role=button name="'+command+'"','press','wait=1')
   rc('mouse','k=move','x=651','y=451','wait=1')
   rc('mouse','k=click','x=651','y=451','wait=1')
   panel=wait('curved spherical face selected',lambda:rc('ui').stdout,lambda s:'Curved face of ' in s or 'Curved face from ' in s)
   print('PICK',sys.argv[1],*[z.strip() for z in panel.splitlines() if 'Curved face' in z or 'Picked:' in z],flush=True)
   (win/(src.stem+'-picked.ui')).write_text(panel)
   rc('grab','out='+str(win/(src.stem+'-picked.png')))
"""
assert needle in s
s=s.replace(needle,extra+needle)
os.environ['W_SERIES']='-pick'
sys.argv=['window',sys.argv[1],str(o/'parts/ball-trim-pole.solid')]
exec(compile(s,str(o/'probes/window.py'),'exec'))
