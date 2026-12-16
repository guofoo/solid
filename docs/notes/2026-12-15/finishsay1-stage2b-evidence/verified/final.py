import subprocess as sp,sys,os
from run import run,base
assert os.environ['CARGO_BUILD_JOBS']=='4' and os.environ['RUST_TEST_THREADS']=='4'
assert sp.check_output(['git','branch','--show-current'],text=True).strip()=='finishsay1'
assert not sp.check_output(['git','status','--short'])
head=sp.check_output(['git','rev-parse','HEAD'],text=True).strip()
commands={
 'build':'cargo build --release --offline -p solid -p solid-remote-client',
 'tables':'cargo test --release --offline -p solid -- bar_answers:: bar_fit:: bar_history:: finish::',
 'guards':'cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::',
 'numbers':'cargo test --release --offline -p solid -- fields:: measurement:: mass_properties:: edit_gate:: deferred_input:: patterns:: dimensions::',
 'engine':'cargo test --release --offline -p solid-engine --no-fail-fast',
 'volumes':'tools/gate/volumes.sh',
 'demos':'tools/gate/demos.sh',
 'replay':'python3 '+str(base.parent/'windowsVerified/replays.py'),
 'audit':'python3 '+str(base.parent/'windowsVerified/audit.py'),
 'windowsN':'python3 '+str(base.parent/'windowsVerified/number_cases.py'),
 'conversion':'cargo test --release --offline -p solid -- converted_angles_and_fractional_lengths_use_the_field_precision_in_status numbers_show_without_trailing_zeros',
 'section':'cargo test --release --offline -p solid -- inspect_view:: fields::tests::panels::section_offset',
 'flat':'cargo test --release --offline -p solid -- selecting_and_finishing_a_sketch_keeps_the_tags_words',
}
problems=[]
for name in sys.argv[1:] or commands:
 assert sp.check_output(['git','rev-parse','HEAD'],text=True).strip()==head
 assert not sp.check_output(['git','status','--short'])
 print(name,head,flush=True)
 with (base/'heads.tsv').open('a') as f:print(name,head,file=f)
 if run(name,commands[name].split()):
  problems.append(name)
  if name=='build':break
print('problems',problems,flush=True)
sys.exit(bool(problems))
