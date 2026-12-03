//! Review G's differential probe with one generated grid and one real part.
use super::*;
use crate::view::replacement::{PreparedMesh, RenderMesh};

const ALL: picking::Bounds = picking::Bounds {
    min: [-1e30; 3],
    max: [1e30; 3],
};

fn full_scan(cx: &mut Cx, mesh: &MeshData) -> Arc<RenderMesh> {
    let mut render = PreparedMesh::new(mesh).upload(cx);
    let mut index = picking::Picking::new(mesh);
    index.triangles = picking::Tree::build((0..mesh.indices.len() / 3).map(|_| ALL));
    index.edges = picking::Tree::build((0..mesh.edges.len().min(mesh.edge_of.len())).map(|_| ALL));
    render.picking = Arc::new(index);
    Arc::new(render)
}

fn plate() -> MeshData {
    use solid_engine::{Engine, MeshEngine};
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/plate.solid");
    let doc = solid_model::Document::open(&path).unwrap();
    let id = doc
        .roots()
        .into_iter()
        .find(|item| item.is_body())
        .unwrap()
        .id;
    let mesh = MeshEngine::new()
        .build(&doc.tagged_solid_of(id).unwrap())
        .unwrap();
    MeshData {
        positions: mesh.positions.clone(),
        normals: mesh.normals.clone(),
        indices: mesh.indices.clone(),
        edges: mesh.edges.clone(),
        edge_of: mesh.edge_of.clone(),
        face_of: mesh.face_of.clone(),
        min: mesh.min,
        max: mesh.max,
    }
}

#[test]
fn indexed_picks_and_select_other_match_a_scan_of_the_drawn_mesh() {
    let mut cx = Cx::new(Box::new(|_, _| {}));
    for mesh in [cube_grid(9, 7), plate()].map(Arc::new) {
        let indexed = Arc::new(PreparedMesh::new(&mesh).upload(&mut cx));
        let scanned = full_scan(&mut cx, &mesh);
        let mut state = State::default();
        state.rect.size = dvec2(800., 600.);
        state.part_picking = true;
        state.shown.push(Shown {
            body: SceneBody {
                id: 1,
                mesh: mesh.clone(),
                matrix: IDENTITY,
                color: [0; 3],
            },
            render: indexed.clone(),
        });
        let mut seed = 0x5eed_u64;
        let mut random = || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 11) as f64 / (1_u64 << 53) as f64
        };
        for view in [
            StandardView::Front,
            StandardView::Top,
            StandardView::Isometric,
        ] {
            state.camera.set_standard(view);
            state.fit_scene(false);
            for wireframe in [false, true] {
                state.display = if wireframe {
                    Display::Wireframe
                } else {
                    Display::ShadedEdges
                };
                for k in 0..80 {
                    let at = if k % 2 == 0 {
                        dvec2(random() * 800., random() * 600.)
                    } else {
                        let edge = (random() * mesh.edges.len() as f64) as usize;
                        let [a, b] = mesh.edges[edge].map(|p| p.map(f64::from));
                        let p = add(a, scale(sub(b, a), random()));
                        let Some([x, y]) = state.to_window(p) else {
                            continue;
                        };
                        dvec2(x + (random() - 0.5) * 6., y + (random() - 0.5) * 6.)
                    };
                    let (origin, dir) = state.ray_at(at);
                    let surface =
                        |state: &State| state.surface(origin, dir).map(|h| (h.body.id, h.triangle));
                    state.shown[0].render = indexed.clone();
                    let expected = (
                        state.pointer_target(at),
                        state.other_parts(at),
                        surface(&state),
                    );
                    state.shown[0].render = scanned.clone();
                    assert_eq!(
                        (
                            state.pointer_target(at),
                            state.other_parts(at),
                            surface(&state)
                        ),
                        expected,
                        "at {at:?} in {view:?}, wireframe {wireframe}"
                    );
                }
            }
        }
    }
}
