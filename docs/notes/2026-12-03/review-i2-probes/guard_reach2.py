from pathlib import Path
import os,subprocess,re
o=Path(os.environ['O']);p=o/'probes2'
bootstrap=(p/'guards2.py').read_text().split('def run(suite,path,code):')[0];exec(compile(bootstrap,'guard build','exec'))
roots=['app/tests','crates/model/tests','crates/engine/tests','crates/viewport/tests','crates/worker/tests','tools/remote/tests','future-crate/tests']
def scan(suite,test,locations):
    code=(p/(suite+'-injection.rs')).read_text()
    for sub in locations:
        dst=root/sub/'review_reach.rs';dst.parent.mkdir(parents=True,exist_ok=True);dst.write_text(code)
    completed=subprocess.run([str(sandbox/'guards'),suite+'::'+test,'--exact','--nocapture'],env=env,cwd=root,capture_output=True,text=True)
    lines=completed.stdout+completed.stderr
    for sub in locations:
        key=sub+'/review_reach.rs';numbers=sorted({int(n) for n in re.findall(re.escape(key)+r':(\d+):',lines)})
        print(suite,sub,len(numbers),numbers,flush=True);(root/key).unlink()
    (o/('i2guard-reach-'+suite+'.log')).write_text(lines)
scan('temp_places','no_test_names_a_place_in_the_temporary_directory_itself',roots)
scan('clocks','no_test_waits_on_a_literal_clock_outside_the_allowed_places',['app/src/tests',*roots])
scan('seam','the_window_asks_the_engine_for_pick_meaning',['app/src','crates/viewport/src'])

