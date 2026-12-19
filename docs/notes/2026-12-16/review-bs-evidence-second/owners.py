from drop import *
old=here/'old'
def trace(t):
    for method,kind in [('worker.submit_with_previous(job,','root'),('worker.submit(job);','nested')]:
        assert t.count(method)==1
        t=t.replace(method,'''eprintln!("BS '''+kind+''' rev={} ids={:?} plane={:?}",job.revision,job.bodies.iter().map(|p|p.0).collect::<Vec<_>>(),job.bodies.iter().filter_map(|(id,r)|if let solid_engine::Solid::OnPlane(row)=r { Some((*id,row.stocks.iter().map(|s|s.owner).collect::<Vec<_>>())) } else {None}).collect::<Vec<_>>());
                '''+method)
    return t
for label,folder in [('new',project),('old',old)]:
    name='app/src/refresh.rs'
    before=(folder/name).read_bytes()
    p=change(folder,'owners-'+label,{name:trace})
    try:assert timed('owners-'+label,build,folder)==0
    finally:apply(folder,p,True)
    assert before==(folder/name).read_bytes()
