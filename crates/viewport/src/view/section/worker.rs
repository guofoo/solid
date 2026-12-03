//! CPU cut geometry and render buffers. Makepad geometry handles stay on the window thread.
use super::*;
use solid_worker::Exit;
use std::{collections::{HashMap, VecDeque}, sync::{Mutex, MutexGuard}};

type Buffers = (Vec<u32>, Vec<f32>);

pub(in crate::view) struct PreparedCut {
    section: Section,
    plane: Plane,
    triangles: Vec<[V3; 3]>,
    picking: picking::Tree,
    bounds: [V3; 2],
    fill: Buffers,
    outline: Buffers,
}

impl PreparedCut {
    pub(in crate::view) fn new(body: &SceneBody, section: Section) -> Self {
        #[cfg(test)]
        super::CUTS.set(super::CUTS.get() + 1);
        let plane = section.local(&body.matrix);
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
        let picking = picking::Tree::build(triangles.iter().map(|&tri| picking::Bounds::points(tri)));
        Self { section, plane, triangles, picking, bounds, fill, outline }
    }

    pub(in crate::view) fn install(self, cx: &mut Cx, body: &SceneBody) -> BodySection {
        let mut upload = |(indices, vertices): Buffers| (!indices.is_empty()).then(|| {
            let geometry = Geometry::new(cx);
            geometry.update(cx, indices, vertices);
            geometry
        });
        BodySection {
            mesh: body.mesh.clone(), matrix: body.matrix, section: self.section, plane: self.plane, bounds: self.bounds,
            triangles: self.triangles, picking: self.picking, geometry: upload(self.fill), outline: upload(self.outline),
        }
    }
}

pub(super) struct Frame {
    pub scene: Arc<[SceneBody]>,
    pub section: Section,
    pub cuts: Vec<PreparedCut>,
}

type Prepare = Box<dyn FnOnce() + Send>;

enum Work {
    Offset(Arc<[SceneBody]>, Section),
    Prepare(Prepare),
}

enum Waiting {
    Body(u64),
    Other(Prepare),
}

#[derive(Default)]
struct Pending {
    offset: Option<(Arc<[SceneBody]>, Section)>,
    bodies: HashMap<u64, (u64, Prepare)>,
    order: VecDeque<Waiting>,
    last_was_offset: bool,
}

impl Pending {
    fn body(&mut self, id: u64, generation: u64, job: Prepare) {
        match self.bodies.entry(id) {
            std::collections::hash_map::Entry::Vacant(slot) => {
                slot.insert((generation, job));
                self.order.push_back(Waiting::Body(id));
            }
            std::collections::hash_map::Entry::Occupied(mut slot) if slot.get().0 <= generation => {
                drop(slot.insert((generation, job)));
            }
            _ => {}
        }
    }

    fn cancel_bodies(&mut self) {
        self.bodies.clear();
        self.order.retain(|job| matches!(job, Waiting::Other(_)));
    }

    fn take(&mut self) -> Option<Work> {
        // A drag must get a turn even while a batch of replacements is waiting.
        // A continuous stream of offsets must likewise let the exact mesh through.
        if !self.last_was_offset || self.order.is_empty() {
            if let Some((scene, section)) = self.offset.take() {
                self.last_was_offset = true;
                return Some(Work::Offset(scene, section));
            }
        }
        self.last_was_offset = false;
        self.order.pop_front().map(|job| Work::Prepare(match job {
            Waiting::Body(id) => self.bodies.remove(&id).unwrap().1,
            Waiting::Other(job) => job,
        }))
    }
}

pub(in super::super) struct SectionWorker {
    pending: Arc<Mutex<Result<Pending, Exit>>>,
    requests: mpsc::SyncSender<()>,
    ready: mpsc::Receiver<Frame>,
}

impl SectionWorker {
    fn pending(&self) -> MutexGuard<'_, Result<Pending, Exit>> {
        self.pending.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub(in crate::view) fn new() -> Self {
        let pending = Arc::new(Mutex::new(Ok(Pending::default())));
        let work = pending.clone();
        let (requests, wakeup) = mpsc::sync_channel(1);
        let (done, ready) = mpsc::channel();
        let thread = std::thread::Builder::new().name("solid-section".into()).spawn(move || {
            solid_worker::supervise(|| {
                while wakeup.recv().is_ok() {
                    loop {
                        let next = work.lock().unwrap().as_mut().ok().and_then(Pending::take);
                        match next {
                            None => break,
                            Some(Work::Prepare(job)) => job(),
                            Some(Work::Offset(scene, section)) => {
                                let cuts = scene.iter().map(|b| PreparedCut::new(b, section)).collect();
                                if done.send(Frame { scene, section, cuts }).is_err() { return; }
                                SignalToUI::set_ui_signal();
                            }
                        }
                    }
                }
            }, |exit| {
                // Drop the senders captured by any commands that could not run.
                *work.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Err(exit);
                SignalToUI::set_ui_signal();
            });
        });
        if thread.is_err() {
            *pending.lock().unwrap() = Err(Exit::Stopped);
            SignalToUI::set_ui_signal();
        }
        Self { pending, requests, ready }
    }

    pub(in crate::view) fn prepare(&self, job: impl FnOnce() + Send + 'static) {
        self.enqueue(|pending| pending.order.push_back(Waiting::Other(Box::new(job))));
    }

    pub(in crate::view) fn prepare_body(&self, id: u64, generation: u64, job: impl FnOnce() + Send + 'static) {
        self.enqueue(|pending| pending.body(id, generation, Box::new(job)));
    }

    pub(in crate::view) fn cancel_bodies(&self) {
        if let Ok(pending) = self.pending().as_mut() { pending.cancel_bodies(); }
    }

    pub(in crate::view) fn request(&self, scene: Arc<[SceneBody]>, section: Section) {
        self.enqueue(|pending| pending.offset = Some((scene, section)));
    }

    pub(super) fn cancel_offset(&self) {
        if let Ok(pending) = self.pending().as_mut() { pending.offset = None; }
    }

    fn enqueue(&self, update: impl FnOnce(&mut Pending)) {
        let mut pending = self.pending();
        let Ok(queue) = pending.as_mut() else { return };
        update(queue);
        if let Err(mpsc::TrySendError::Disconnected(())) = self.requests.try_send(()) {
            *pending = Err(Exit::Stopped);
            SignalToUI::set_ui_signal();
        }
    }

    pub(in crate::view) fn failure(&self) -> Option<Exit> {
        self.pending().as_ref().err().copied()
    }

    pub(super) fn latest(&self, scene: &Arc<[SceneBody]>) -> Option<Frame> {
        self.ready.try_iter().filter(|f| Arc::ptr_eq(&f.scene, scene)).last()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_disconnected_section_worker_does_not_panic_or_hold_the_callback() {
        let (requests, wakeup) = mpsc::sync_channel(1);
        drop(wakeup);
        let (_, ready) = mpsc::channel();
        let worker = SectionWorker { pending: Arc::new(Mutex::new(Ok(Pending::default()))), requests, ready };
        let (callback, called) = mpsc::channel::<()>();
        worker.prepare(move || { let _ = callback.send(()); });
        assert_eq!(called.try_recv(), Err(mpsc::TryRecvError::Disconnected));
        assert_eq!(worker.failure(), Some(Exit::Stopped));
    }

    #[test]
    fn an_offset_job_that_panics_publishes_no_cap_and_releases_waiting_preparation() {
        let worker = SectionWorker::new();
        let plane = Section { point: [0.; 3], normal: [1., 0., 0.] };
        let invalid = MeshData {
            // This triangle has no vertices. It triggers a panic in the cap job itself.
            indices: vec![0, 1, 2], min: [-1.; 3], max: [1.; 3], ..Default::default()
        };
        let scene = Arc::from([SceneBody {
            id: 1, mesh: Arc::new(invalid), matrix: crate::math::IDENTITY, color: [0; 3],
        }]);
        worker.request(scene, plane);
        let (send, lost) = mpsc::channel();
        worker.prepare(move || { let _ = send.send(()); });
        assert!(matches!(worker.ready.recv_timeout(crate::GATE_WAIT),
            Err(mpsc::RecvTimeoutError::Disconnected)));
        assert_eq!(worker.failure(), Some(Exit::Panicked));
        assert_eq!(lost.try_recv(), Err(mpsc::TryRecvError::Disconnected));

        let fresh = SectionWorker::new();
        fresh.request(Arc::default(), plane);
        let next = fresh.ready.recv_timeout(crate::GATE_WAIT).unwrap();
        assert_eq!(next.section, plane);
    }

    #[test]
    fn a_held_worker_keeps_the_latest_offset_and_each_bodys_newest_generation() {
        let worker = SectionWorker::new();
        let scene: Arc<[SceneBody]> = Arc::default();
        let section = |x| Section { point: [x, 0., 0.], normal: [1., 0., 0.] };
        let wait = crate::GATE_WAIT;
        let (event, events) = mpsc::channel();
        let (release, blocked) = mpsc::channel::<()>();
        let started = event.clone();
        worker.prepare(move || {
            started.send(0).unwrap();
            blocked.recv().unwrap();
        });
        assert_eq!(events.recv_timeout(wait).unwrap(), 0);
        for (id, generation, value) in [(1, 0, 10), (2, 0, 20), (1, 2, 12), (1, 1, 11)] {
            let event = event.clone();
            worker.prepare_body(id, generation, move || event.send(value).unwrap());
        }
        for i in 1..=100 { worker.request(scene.clone(), section(f64::from(i))); }
        worker.prepare(move || event.send(100).unwrap());
        release.send(()).unwrap();
        assert_eq!(events.recv_timeout(wait).unwrap(), 12);
        assert_eq!(events.recv_timeout(wait).unwrap(), 20);
        assert_eq!(events.recv_timeout(wait).unwrap(), 100);
        let cuts: Vec<_> = worker.ready.try_iter().collect();
        assert_eq!(cuts.len(), 1);
        assert_eq!(cuts[0].section, section(100.));
    }

    #[test]
    fn cancelling_old_body_requests_preserves_other_callers() {
        let mut pending = Pending::default();
        let (send, recv) = mpsc::channel();
        let obsolete = send.clone();
        pending.body(1, 1, Box::new(move || obsolete.send(1).unwrap()));
        pending.order.push_back(Waiting::Other(Box::new(move || send.send(2).unwrap())));
        // The viewport invalidates its whole body generation when the planned recipes change.
        pending.cancel_bodies();
        let Some(Work::Prepare(job)) = pending.take() else { panic!("unrelated job was discarded") };
        job();
        assert_eq!(recv.try_recv().unwrap(), 2);
        assert!(pending.take().is_none());
    }
}
