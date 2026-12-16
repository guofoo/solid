from drop import *
old=here/'old'
def trace(t):
    for method,kind in [('worker.submit_with_previous(job,','root'),('worker.submit(job);','nested')]:
        assert t.count(method)==1
        t=t.replace(method,'''eprintln!("BS '''+kind+''' rev={} ids={:?} plane={:?}",job.revision,job.bodies.iter().map(|p|p.0).collect::<Vec<_>>(),job.bodies.iter().filter(|p|matches!(&p.1,solid_engine::Solid::OnPlane(_))).map(|p|p.0).collect::<Vec<_>>());
                '''+method)
    return t
for label,folder in [('new',project),('old',old)]:
    if not folder.exists():archive(folder,'546a5611')
    name='app/src/refresh.rs'
    before=(folder/name).read_bytes()
    p=change(folder,'count-'+label,{name:trace})
    try:assert timed('build-'+label,build,folder)==0
    finally:apply(folder,p,True)
    assert before==(folder/name).read_bytes()
