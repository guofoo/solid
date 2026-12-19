from timed import *
T='cargo test --release --offline -p solid --'.split()
for key,args in [('map','field_numbers::'),('bar','bar_answers:: bar_fit:: bar_history:: finish::'),('fields','fields:: panel_text:: patterns:: dimensions:: dimension_edit:: deferred_input:: edit_gate::'),('guards','tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::')]:
 run(key,T+args.split())
demo=next(line for line in (R.parent/'runs.tsv').read_text().splitlines() if line.startswith('demos\t')).split('\t')[-1].split()
assert len(demo)==30
assert all('demos/v0.'+str(i)+'.sh' in demo for i in [7,11,21])
run('demos',demo)
