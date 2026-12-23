//! Independent integral of a single straight bevel on polyhedral stock.
//! Integrate only the part cut off. Its new face is in the plane through
//! our origin so contributes no tetrahedra. No second solid or Boolean.
use super::{Body, EdgeId, Kernel};
use crate::tess::ChamferSnapshot;
use makepad_csg_brep::curve::curve::CurveKind;
use makepad_csg_brep::math::Vec3;
use makepad_csg_brep::mass::integrator::properties::brep_area;
use makepad_csg_brep::topology::{brep::p1, edge, face};

#[derive(Default)]
struct Cut {
    volume: f64,
    moment: [f64; 3],
    area_lost: f64,
    work: f64,
}

impl Cut {
    // Clip a loop to the removed side of the bevel. Even if this
    // disconnects the polygon the joining segments on the cut cancel
    // in the oriented sum.
    fn face(&mut self, points: &[Vec3], normal: Vec3, bevel: Vec3) {
        let mut clipped = Vec::new();
        for (a,b) in points.iter().copied().zip(points.iter().copied().cycle().skip(1)) {
            let (u,v)=(a.dot(bevel),b.dot(bevel));
            if u>=0. {clipped.push(a);}
            if (u>=0.)!=(v>=0.) {clipped.push(a+(b-a)*(u/(u-v)));}
        }
        if clipped.len()<3{return;}
        let a=clipped[0];
        let mut area=0.;
        let mut volume=0.;
        let mut moment=[0.;3];
        for pair in clipped[1..].windows(2){
            let (b,c)=(pair[0],pair[1]);
            let twice=(b-a).cross(c-a);
            area+=0.5*twice.dot(normal);
            let dv=a.dot(twice)/6.;
            volume+=dv;
            self.work+=dv.abs();
            let p=(a+b+c)*(dv/4.);
            for (m,q) in moment.iter_mut().zip([p.x,p.y,p.z]){*m+=q;}
        }
        // An upward loop can belong to either side of the material.
        let sign=area.signum();
        self.volume+=volume*sign;
        for (m,q) in self.moment.iter_mut().zip(moment){*m+=q*sign;}
        // Projecting all removed faces onto the bevel gives the new
        // area, since a closed surface has zero vector area.
        self.area_lost+=area.abs()*(1.-normal.dot(bevel));
    }
}

pub(super) fn local(
    k:&Kernel,stock:&mut Body,result:&Body,edges:&[EdgeId],snap:&ChamferSnapshot,size:f64,stock_area:f64
)->Option<[f64;2]> {
    let [target]=snap.targets.as_slice() else{return None};
    if edges.len()!=1 || !matches!(target.curve.kind(),CurveKind::Line(_)){return None}
    let (_,n1)=snap.faces[target.f1_idx].plane?;
    let (_,n2)=snap.faces[target.f2_idx].plane?;
    let bevel=(n1+n2).unitize().ok()?;
    let sine=((1.-n1.dot(n2))*0.5).sqrt();
    let axis=target.p_end-target.p_start;
    let length=axis.length();
    let along=axis.unitize().ok()?;
    let mid=target.p_start+axis*0.5;
    let tol=64.*f64::EPSILON*mid.max_dimension().max(length).max(1.);
    let mut setback=size;
    // When the entire side ends short of Size compare with the
    // limiting bevel. A local notch does not limit the rest of a rail.
    for f in [target.f1_id,target.f2_id]{
        let mut width=0_f64;
        for id in face::p4::vertices(stock,f,None,false,None).ok()? {
            width=width.max((stock.vertex(id).ok()?.point-mid).cross(along).length());
        }
        if width<size-5.*stock.tolerance()-tol{return None;}
        setback=setback.min(width);
    }
    let origin=mid-bevel*(setback*sine);
    let faces=p1::faces(stock,None).ok()?;
    if faces.len()!=snap.faces.len(){return None}
    for id in p1::edges(stock,None).ok()? {
        if !matches!(edge::curve(stock,id).ok()??.kind(),CurveKind::Line(_)){return None;}
    }
    let mut cut=Cut::default();
    for (f,old) in faces.into_iter().zip(&snap.faces) {
        let (_,normal)=old.plane?;
        if face::p4::upward_loopuses(stock,f,false,None).ok()?.len()!=1{return None}
        let mut points=Vec::new();
        for id in face::p4::vertices(stock,f,None,false,None).ok()? {
            let p=stock.vertex(id).ok()?.point;
            let r=p-mid;
            // Only a supporting wedge bounded by the picked span.
            if r.dot(n1)>tol||r.dot(n2)>tol||r.dot(along).abs()>length*0.5+tol{return None}
            points.push(p-origin);
        }
        cut.face(&points,normal,bevel);
    }
    let (v0,c0)=crate::query::volume_centre(k,stock).ok()?;
    let mut copy=result.clone();
    let (v,c)=crate::query::volume_centre(k,&mut copy).ok()?;
    let area=brep_area(k,&mut copy,1e-9).ok()?;
    let wanted=v0-cut.volume;
    if !(cut.volume>0. && wanted>0. && v>0.){return None}
    let mut dv=(wanted-v).abs();
    // A signed volume discrepancy can cancel even when a first
    // moment changes. Reserve enough of the centre allowance separately
    // for each coordinate (the box diagonal spans the picked length).
    for (i,o) in [origin.x,origin.y,origin.z].into_iter().enumerate(){
        let error=((c0[i]-c[i])*v0-(o-c[i])*cut.volume-cut.moment[i]).abs();
        dv=dv.max(error*v/(2.*length*wanted));
    }
    let da=(stock_area-cut.area_lost-area).abs();
    let eps=64.*f64::EPSILON;
    Some([dv+eps*(v0+cut.work),da+eps*(stock_area+area)])
}
