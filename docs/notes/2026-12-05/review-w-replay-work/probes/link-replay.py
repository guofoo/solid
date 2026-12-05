from pathlib import Path
import os,subprocess,sys,json
o=Path(__file__).resolve().parents[1];old=o.parent; root=Path.cwd(); name=sys.argv[1]
code=(root/'crates/model/tests/measure_table.rs').read_text().split('/// What a row knows independently')[0].replace('../../engine/tests/common/facet_cases.rs',str(root/'crates/engine/tests/common/facet_cases.rs'))
tail=(o/'probes/worker-tail.rs').read_text().replace('Ok(s)=>inspect','Some(s)=>inspect').replace('Err(e)=>println!("ERR\\t{name}\\t{:?}",e)','None=>println!("ERR\\t{name}\\tno recipe")')
(o/'probes'/('worker-'+name+'.rs')).write_text(code+tail)
env=os.environ.copy();env['CARGO_MANIFEST_DIR']=str(root/'crates/model')
directory=root if name=='head' else o/'baseline'
script=(old/'probes/link.py').read_text().replace("'--edition=2021'","'--crate-name','replay_worker','--edition=2021'")
link=o/'probes'/('link-'+name+'.py');link.write_text(script)
subprocess.run([sys.executable,link,o/'probes'/('worker-'+name+'.rs'),o/('worker-'+name)],env=env,cwd=directory,check=True)
