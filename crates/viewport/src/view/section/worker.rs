//! CPU cut geometry and render buffers. Makepad geometry handles stay on the window thread.
use super::*;

type Buffers = (Vec<u32>, Vec<f32>);

pub(in crate::view) struct PreparedCut {
    plane: Plane,
    triangles: Vec<[V3; 3]>,
    bounds: [V3; 2],
    fill: Buffers,
    outline: Buffers,
}

impl PreparedCut {
    pub(in crate::view) fn new(body: &SceneBody, plane: Plane) -> Self {
        let triangles = cap_triangles(&body.mesh, plane);
        let mut bounds = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
        let vertices = sketch::fill_vertices(triangles.iter().flatten().map(|p| {
            let world = apply(&body.matrix, *p);
            for i in 0..3 {
                bounds[0][i] = bounds[0][i].min(world[i]);
                bounds[1][i] = bounds[1][i].max(world[i]);
            }
            p.map(|v| v as f32)
        }));
        let fill = ((0..(triangles.len() * 3) as u32).collect(), vertices);
        let outline = if triangles.is_empty() { Default::default() } else {
            let segments: Vec<_> = cut_segments(&body.mesh, plane).into_iter()
                .map(|s| s.map(|p| p.map(|v| v as f32))).collect();
            line_buffers(&segments)
        };
        Self { plane, triangles, bounds, fill, outline }
    }

    pub(in crate::view) fn install(self, cx: &mut Cx, body: &SceneBody) -> BodySection {
        let mut upload = |(indices, vertices): Buffers| (!indices.is_empty()).then(|| {
            let geometry = Geometry::new(cx);
            geometry.update(cx, indices, vertices);
            geometry
        });
        BodySection {
            mesh: body.mesh.clone(), matrix: body.matrix, plane: self.plane, bounds: self.bounds,
            triangles: self.triangles, geometry: upload(self.fill), outline: upload(self.outline),
        }
    }
}

pub(super) struct Frame {
    pub scene: Arc<[SceneBody]>,
    pub section: Section,
    pub cuts: Vec<PreparedCut>,
}

enum Work {
    Offset(Arc<[SceneBody]>, Section),
    Replacement(Box<dyn FnOnce() + Send>),
}

pub(in super::super) struct SectionWorker {
    requests: mpsc::Sender<Work>,
    ready: mpsc::Receiver<Frame>,
}

impl SectionWorker {
    pub(in crate::view) fn new() -> Self {
        let (requests, jobs) = mpsc::channel::<Work>();
        let (done, ready) = mpsc::channel();
        std::thread::spawn(move || while let Ok(first) = jobs.recv() {
            let mut offset = None;
            for job in std::iter::once(first).chain(jobs.try_iter()) {
                match job {
                    Work::Offset(scene, plane) => offset = Some((scene, plane)),
                    Work::Replacement(build) => build(),
                }
            }
            let Some((scene, section)) = offset else { continue };
            let cuts = scene.iter().map(|b| PreparedCut::new(b, section.local(&b.matrix))).collect();
            if done.send(Frame { scene, section, cuts }).is_err() { break; }
            SignalToUI::set_ui_signal();
        });
        Self { requests, ready }
    }

    pub(in crate::view) fn prepare(&self, job: impl FnOnce() + Send + 'static) {
        self.requests.send(Work::Replacement(Box::new(job))).expect("section worker stopped");
    }

    pub(in crate::view) fn request(&self, scene: Arc<[SceneBody]>, section: Section) {
        let _ = self.requests.send(Work::Offset(scene, section));
    }

    pub(super) fn latest(&self, scene: &Arc<[SceneBody]>) -> Option<Frame> {
        self.ready.try_iter().filter(|f| Arc::ptr_eq(&f.scene, scene)).last()
    }
}
