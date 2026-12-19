from run import *
commands=[
 ('build','cargo build --release --offline -p solid -p solid-remote-client'),
 ('windows','python3 '+str(folder/'measure.py')+' final'),
 ('guards','cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::'),
 ('modules','cargo test --release --offline -p solid -- patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources:: refresh::tests::health_table:: file_commands:: working_files:: --show-output'),
 ('volumes','tools/gate/volumes.sh'),
 ('demos','tools/gate/demos.sh'),
 ('model','cargo test --release --offline -p solid-model'),
]
bad=[]
for label,cmd in commands:
    assert not sp.check_output(['git','status','--short'])
    assert sp.check_output(['git','rev-parse','HEAD']).decode().strip()==sys.argv[1]
    if run(label,cmd.split()):
        bad.append(label)
        if label=='build':break
print('failed:',bad)
sys.exit(bool(bad))
