use solid_engine::inspect_exact_body;
use solid_model::Document;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

#[test]
fn probe_volumes_txt_reach() {
    let root = root();
    let text = std::fs::read_to_string(root.join("tools/gate/volumes.txt")).unwrap();
    println!("file\tbody\tstatus\tplane\tbs_plan\tbs_curv\toffset\tcone\tsphere\ttorus\textr\trev\tother\tdeg_gt1_pl\tmax_uv_gap\tmax_uv_gap_pbs\tkernel_vol\tvol_err\tmesh_tri_vol\tfine_vol\tdiff_k_fine\tratio_v_err\tkernel_area\tarea_err\tfine_area\tdiff_a_fine\tfine_chord\tfine_tris");
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split(" | ").collect();
        if cols.len() < 3 {
            continue;
        }
        let file = cols[0];
        let body_col = cols[1];
        let status = cols[2];
        if status != "exact" {
            println!("{file}\t{body_col}\t{status}");
            continue;
        }
        let id: u64 = body_col.rsplit('#').next().unwrap().trim().parse().unwrap();
        let doc = Document::open(&root.join(file)).unwrap();
        let solid = doc.tagged_solid_of(id).unwrap();
        let ins = inspect_exact_body(&solid, 0.002).unwrap();
        let diff_v = ins.kernel_vol - ins.fine_vol;
        let diff_a = ins.kernel_area - ins.fine_area;
        let ratio = if ins.vol_err > 0.0 { diff_v.abs() / ins.vol_err } else { 0.0 };
        println!(
            "{file}\t{body_col}\texact\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3e}\t{:.3e}\t{:.9}\t{:.3e}\t{:.9}\t{:.9}\t{:+.6e}\t{:.2e}\t{:.9}\t{:.3e}\t{:.9}\t{:+.6e}\t{:.4}\t{}",
            ins.n_plane, ins.n_bspline_planar, ins.n_bspline_curved, ins.n_offset,
            ins.n_cone, ins.n_sphere, ins.n_torus, ins.n_extrusion, ins.n_revolution, ins.n_other,
            ins.n_deg_gt1_uv_on_planar,
            ins.max_uv_gap_all, ins.max_uv_gap_planar_bspline,
            ins.kernel_vol, ins.vol_err, ins.mesh_tri_vol, ins.fine_vol, diff_v, ratio,
            ins.kernel_area, ins.area_err, ins.fine_area, diff_a,
            ins.fine_chord, ins.fine_tris,
        );
    }
}
