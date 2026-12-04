pub(crate) fn probe_a(m: &solid_engine::Mesh) -> bool { m.face_names[0].is_some() }
pub(crate) fn probe_b(m: &solid_engine::Mesh, i: usize) -> bool { m.face_description(i).is_some_and(|d| d.starts_with("Hole")) }
pub(crate) fn probe_c(m: &solid_engine::Mesh) -> bool { let solid_engine::Mesh { face_names, .. } = m; face_names[0].is_some() }
pub(crate) fn probe_d(n: &solid_engine::PickName) -> bool { matches!(n.description.as_str(), "Top") }
pub(crate) fn probe_e(n: &solid_engine::PickName) -> bool { n.description == "Top" }
pub(crate) fn probe_f(n: &solid_engine::PickName) -> bool { let d = &n.description; d.contains("Hole") }
pub(crate) fn probe_g(m: &solid_engine::Mesh, i: usize) -> bool { m.edge_name(i).is_some_and(|n| format!("{n:?}").contains("Hole")) }

fn branch(n: &PickName)->bool { n.description == String::from("Top") } // NEW1
fn branch2(n: &PickName)->bool { "Top" == n.description } // NEW2
fn branch3(n: &PickName)->bool { n.description.eq("Top") } // NEW3
fn branch4(n: &PickName)->bool { matches!(&*n.description, "Top") } // NEW4
fn branch5(m: &Mesh)->bool { let table = &m. // NEW5
face_names; table[0].is_some() }
