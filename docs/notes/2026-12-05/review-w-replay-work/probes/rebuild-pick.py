from pathlib import Path
import os,sys
r=Path(__file__).resolve().parents[1];old=r.parent;which=sys.argv[1]
s=(old/'probes/window.py').read_text().replace("root.parent/'gate/target/release/solid'","Path('/private/tmp/claude-501/s/283008210176/scratchpad/main-bin/solid')")
marker="   if os.getenv('W_SAVE'):"
extra="""   if 'mm, volume ' not in finished:
    rc('key','c=KeyB','logo=1','wait=1')
    started=wait('fresh Rebuild submitted',tree,lambda q:'checking exact geometry' in q.lower() or ('mm, volume ' in q and 'approximate: ' not in q))
    finished=wait('Rebuild produced a final body',tree,lambda q:'checking exact geometry' not in q.lower() and ('mm, volume ' in q or ('mm, about ' in q and 'approximate:' in q)))
   if 'mm, volume ' not in finished:
    print('Rebuild also timed out',flush=True)
   else:
    for command in ['Select','Fit']:rc('ui','act','q=role=button name="'+command+'"','press','wait=1')
    for x,y in [(651,451),(630,440),(675,440),(620,465),(658,423),(676,470)]:
     rc('mouse','k=move','x='+str(x),'y='+str(y),'wait=1')
     rc('mouse','k=click','x='+str(x),'y='+str(y),'wait=1')
     q=rc('ui').stdout
     if 'Curved face of ' in q or 'Curved face from ' in q:
      print('PICK',*[a.strip() for a in q.splitlines() if 'Curved face' in a or 'Picked:' in a],flush=True);(win/'picked.txt').write_text(q);break
    else:print('Final exact geometry, no curved face selected at the six sampled locations',flush=True)
"""
os.environ['W_SERIES']='-rebuilt-pick';sys.argv=['window',which,str(old/'parts/ball-trim-pole.solid')]
exec(compile(s.replace(marker,extra+marker),__file__,'exec'))
