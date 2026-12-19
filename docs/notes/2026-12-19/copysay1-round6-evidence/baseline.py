from run import *
from shutil import copyfile
os.environ['R5_BASELINE']=str(folder.parent/'baseline.bytes')
for label,src,name in [('comparison',folder.parent/'compare_bytes.rs','r6_compare_bytes'),('final-measure',folder/'measure.rs','measure_r6')]:
    p=Path('crates/model/tests')/(name+'.rs')
    assert not p.exists()
    copyfile(src,p)
    try:
        assert not run(label, ('cargo test --release --offline -p solid-model --test '+name+' -- --nocapture').split())
    finally:
        p.rename(folder/p.name)
