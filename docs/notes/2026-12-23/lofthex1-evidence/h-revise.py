import os,pathlib
d=pathlib.Path(os.environ['P'])/'h-test'
p=d/'main.rs'
s=p.read_text()
s=s.replace('&[55.,70.,50.],&[50.,62.,65.,53.]','&[50.,82.,52.],if n==3{&[50.,92.,92.,50.]}else{&[50.,78.,78.,50.]}')
s=s.replace('    let position=[place,0.,0.];','    let position=[place,0.,0.];')
# Move and turn the already-constructed stock and both components of every pick.
a=s.index('    let position=')
b=s.index('\n }\n}',a)
s=s[:a]+'''    let mut picks:Vec<_>=planes.iter().filter(|p|p.open).map(|p|p.pick).collect();
    let position=[place,0.,0.];
    let rotation=[angle,0.,0.];
    move_picks(&mut picks,scale,position,rotation);
    let shell=doc.shell_faces(id,wall,picks).unwrap();
    // A placement set before adding the modifier would move to the finished shell.
    doc.set_position(id,[place-sketch_x,0.,0.]);
    doc.set_rotation(id,rotation);
    doc.tagged_solid_of(shell).unwrap()'''+s[b:]
a=s.index('unsafe extern')
s=s[:a]+'''fn move_picks(picks:&mut [solid_engine::FacePick],scale:f64,position:P3,rotation:P3){
    let m=placement_matrix(position,rotation);
    let rotate=|[x,y,z]:P3|m.map(|[a,b,c,_]|a*x+b*y+c*z);
    for q in picks{
        q.point=planes::add(position,rotate(q.point.map(|x|x*scale)));
        q.normal=rotate(q.normal);
    }
}

'''+s[a:]
s=s.replace('let stock=Stock{n,radii,height:75.,lean};','let stock=Stock{n,radii,height:75.,lean};')
p.write_text(s)
p=d/'controls.rs'
s=p.read_text()
s=s.replace('    for t in [0.05_f64,0.5,2.,3.,9.9]{','''    for scale in [0.1_f64,1.,10.]{
    for (x,angle) in [(0.,0.),(1000.,0.),(0.,17.)]{
    for wall in [0.05_f64,0.5,2.,3.*scale,9.9*scale]{
        let t=wall/scale;
        if t>=10.{continue;}''').replace('[0.,0.,z]','[0.,0.,z*scale]').replace('vertices.map(|to|Segment::Line{to})','vertices.map(|p|Segment::Line{to:p.map(|c|c*scale)})')
s=s.replace('            let id=doc.shell_faces(id,t,picks).unwrap();','''            move_picks(&mut picks,scale,[x,0.,0.],[angle,0.,0.]);
            let shell=doc.shell_faces(id,wall,picks).unwrap();
            doc.set_position(id,[x,0.,0.]);
            doc.set_rotation(id,[angle,0.,0.]);''')
s=s.replace('format!("arm/{t}/{opening:?}"),doc.tagged_solid_of(id).unwrap(),[v,area],1.','format!("arm/{wall}/{opening:?}/{scale}/{x}/{angle}"),doc.tagged_solid_of(shell).unwrap(),[v*scale.powi(3),area*scale.powi(2)],scale').replace('// 32 side','}}\n// 32 side')
s=s.replace('        for t in [0.05,0.5,2.,planes::near_fill(&planes)]{','''        let limit=planes::near_fill(&planes);
        for scale in [0.1_f64,1.,10.]{
        for (x,angle) in [(0.,0.),(1000.,0.),(0.,17.)]{
        for t in [0.05,0.5,2.,limit*scale]{''').replace('start:[40.,0.]','start:[40.*scale,0.]').replace('to:[q[0],q[1]]','to:[q[0]*scale,q[1]*scale]').replace('doc.extrude(sk,50.)','doc.extrude(sk,50.*scale)')
s=s.replace('let id=doc.shell_faces(id,t,planes.iter().filter(|p|p.open).map(|p|p.pick).collect()).unwrap();','''let mut picks:Vec<_>=planes.iter().filter(|p|p.open).map(|p|p.pick).collect();
            move_picks(&mut picks,scale,[x,0.,0.],[angle,0.,0.]);
            let shell=doc.shell_faces(id,t,picks).unwrap();
            doc.set_position(id,[x,0.,0.]);
            doc.set_rotation(id,[angle,0.,0.]);''').replace('format!("many/{t}/{opening:?}"),doc.tagged_solid_of(id).unwrap(),planes::figures(&planes,t,1.),1.','format!("many/{t}/{opening:?}/{scale}/{x}/{angle}"),doc.tagged_solid_of(shell).unwrap(),planes::figures(&planes,t,scale),scale')
s+='}}\n'
p.write_text(s)
