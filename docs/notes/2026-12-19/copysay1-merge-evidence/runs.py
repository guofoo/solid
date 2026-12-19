from run import *
import shutil
rev=sp.check_output(['git','rev-parse','HEAD'])
def clean():
 assert sp.check_output(['git','rev-parse','HEAD'])==rev
 assert not sp.check_output(['git','status','--short'])
def check(label,cmd):
 clean()
 if run(label,cmd.split()):sys.exit(1)
app='cargo test --release --offline -p solid -- '
model='cargo test --release --offline -p solid-model --test '
engine='cargo test --release --offline -p solid-engine --test '
check('fields',app+'fields::tests::dimensions_from_geometry::')
check('guards-final',app+'tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::')
check('build','cargo build --release --offline -p solid -p solid-remote-client')
p=Path('crates/model/tests/measure_merged.rs')
assert not p.exists()
shutil.copyfile(Path(os.environ['PRE'])/'measure.rs',p)
try:
 if run('final-measure',(model+'measure_merged -- --nocapture').split()):sys.exit(1)
finally:
 p.rename(folder/p.name)
check('windows','python3 '+str(folder/'measure.py')+' final')
check('exact',engine+'exact')
check('maker',engine+'copy_names --test finish --test edge_members --test hole_profiles --test repeat_seed')
check('copykept',model+'copykept')
check('references',model+'part_references --test round_part_dimensions --test dimensions --test fully_fixed_edits --test plane_projections --test sketch_more --test sketch_review --test sketch_tools --test trim_meetings')
check('modules',app+'patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources:: refresh:: file_commands:: working_files:: visit::')
check('demos','tools/gate/demos.sh')
clean()
