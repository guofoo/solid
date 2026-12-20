import subprocess,os,time,pathlib
root=pathlib.Path(os.environ['REVIEW'])
now=lambda:int(subprocess.check_output(['/bin/date','+%s']))
for k,fn,x,y,t in [('spread','mesh_engine','if uncertain { picks.spread.blend','if false && uncertain { picks.spread.blend',['--test','loft_saved_finishes','every_finish_on_a_leaning_side_edge_writes_its_figure_within_one_step']),('identity','sections','if joins.iter().any(Option::is_some) &&','if false && joins.iter().any(Option::is_some) &&',[]),('tags','sections',' && corner.iter().any(|&c| c);',';',[])]:
 p=pathlib.Path('crates/engine/src/'+fn+'.rs');s=p.read_text();assert s.count(x)==1
 (root/('original-'+p.name)).write_text(s)
 t=t or ['--lib','sections::tests::a_loft_whose_triangles_are_the_old_rules_is_the_old_rules_mesh']
 with (root/(k+'.log')).open('w') as out:
    print('BEGIN',k,t[-1],file=out,flush=True);a=now()
    try:
        p.write_text(s.replace(x,y))
        r=subprocess.run(['cargo','test','--release','--offline','-p','solid-engine',*t,'--','--nocapture'],stdout=out,stderr=subprocess.STDOUT)
    finally:p.write_text(s)
    print(k,r.returncode,now()-a,file=(root/'times').open('a'),flush=True)
 assert 'panicked at' in (root/(k+'.log')).read_text()
