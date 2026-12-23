use super::{attributes,p1::{OffsetExecutive,OffsetOperation},p2::{offset_brep_simple, OffsetNotifications}};
use crate::{error::EntityRef,topology::{BrepId,brep::local_operation::local_operation},surface::{surface::Surface,plane::Plane}};

fn moved(k:&mut Kernel, mut b:Brep, distance:f64, deck:bool, direct:bool)->crate::error::Result<Brep>{
    let faces=p1::faces(&b,None)?;
    let f=*faces.iter().find(|&&f|corners(&b,f).iter().all(|p|if deck {(p.z-40.).abs()<1e-7}else{(p.x-70.).abs()<1e-7})).unwrap();
    let n=if deck{Vec3::Z}else{Vec3::X};
    let origin=if deck {40.}else{70.};
    let moved=Surface::from(Plane::from_normal(n*(origin+distance),n));
    b.set_key(attributes::original_key(EntityRef::Brep(BrepId::from_index(0))).key);
    let mut records=attributes::simple_records(&b);
    let mut store=AttributeStore::default();
    let mut notifications=OffsetNotifications{
        records:&mut records,attributes:&mut store,original_key_of:&attributes::original_key,result_key_of:&attributes::result_key,
        original_curve_ref:&attributes::original_curve,result_curve_ref:&attributes::result_curve,boolean_source_lists:&attributes::source_lists,
        result_brep:attributes::result_key(EntityRef::Brep(BrepId::from_index(0))),merge_identities:Some(&attributes::SimpleIdentities)
    };
    if !direct {
        local_operation(k,&mut b,&[f],vec![moved],&mut notifications)?;
        return Ok(b);
    }
    let mut surfaces:Vec<Surface>=faces.iter().map(|&id|face::p2::surface(&b,id).unwrap().unwrap().copy_and_add_analytics(k).unwrap()).collect();
    surfaces[faces.iter().position(|&id|id==f).unwrap()]=moved;
    let tol=b.tolerance();
    let mut exec=OffsetExecutive::new(OffsetOperation::LocalOperation,50.,tol/2.);
    exec.set_local_surfaces(&faces,surfaces);
    exec.set_extend_convex_edges(true);
    exec.set_inset(true);
    exec.do_extended_offset(k,Some(&mut b),&mut notifications)
}
#[test]
fn guard_experiment(){
    let which=std::env::var("DROP_GUARD").unwrap();
    for mode in 0..6{
        if which=="inset" && mode>=2 || which=="operation" && mode<2 {continue;}
        for t in [0.05,1.,5.,10.,-0.05,-1.,-5.]{
            if mode<2 && t<0.{continue;}
            for aux in [false,true] {
                let mut k=Kernel::default();
                k.fixes=UpstreamFixes::all();
                let mut b=stock(&mut k);
                eprintln!("CASE\t{mode}\t{t}\t{aux}");
                let result=if mode==0{
                    offset_brep_simple(&mut k,&mut b,OffsetOptions{distance:t,extend_convex_edges:true,merge_results:aux})
                }else if mode==1{
                    let floor:Vec<_>=p1::faces(&b,None).unwrap().into_iter().filter(|&f|corners(&b,f).iter().all(|p|p.z.abs()<1e-8)).collect();
                    shell_brep_simple(&mut k,&b,ShellOptions{offset:OffsetOptions{distance:t,extend_convex_edges:true,merge_results:true},..ShellOptions::default()},if aux{&floor}else{&[]})
                }else{
                    k.fixes.local_operation_step_walls=aux;
                    moved(&mut k,b,t,mode%2==0,mode>=4)
                };
                match result{
                  Ok(mut body)=>{
                    let attrs=PropertyAttributes{store:&AttributeStore::default(),key_of:&|_|ObjectKey(0)};
                    let v=brep_volume(&k,&mut body,1e-9,&attrs);
                    let mut pts:Vec<_>=p1::vertices(&body,None).unwrap().into_iter().map(|id|format!("{:?}",body.vertex(id).unwrap().point)).collect();
                    pts.sort();
                    eprintln!("ANSWER\t{}\t{}\t{v:?}\t{:?}",p1::num_faces(&body),pts.len(),pts);
                  }
                  Err(e)=>eprintln!("ANSWER\terr\t-\t{e:?}\t-")
                }
            }
        }
    }
}
