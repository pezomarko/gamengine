//! The thread that builds a zone's tiles off the tick's thread (docs/WORLD.md 7, "As built:
//! tiles built off the tick's thread"). One a zone on land: a renewal posts it one job (the
//! tiles it picked and a copy of the store, `gm_nav::tiles::TileJob`), and the next renewal
//! takes the results in, waiting for them there if they are not finished, so that the tick a
//! tile comes into use never hangs on this thread's speed. It lives here and not in gm-nav,
//! which is in the browser's build.

use std::sync::{Arc, Mutex, mpsc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use glam::Vec3;
use gm_core::collide::Aabb;
use gm_core::fixture::FixtureWorld;
use gm_core::trace::CollisionWorld;
use gm_nav::tiles::{Land, TileBuilt, TileJob};

use super::land::{Ground, Roads};

/// The land's collider as the worker keeps it, shared with the zone for as long as it lives.
pub type Collider = dyn CollisionWorld + Send + Sync;

/// A job and what its build reads besides the store: the fixture boxes of the world the
/// renewal floods against, the places that seed the tiles, the ground and the roads.
pub(super) struct Work {
    pub job: TileJob,
    pub solids: Vec<Aabb>,
    pub places: Arc<Vec<Vec3>>,
    pub ground: Arc<Ground>,
    pub roads: Option<Arc<Roads>>,
}

/// The worker: a thread that runs the jobs posted to it one after the other, in the order
/// posted, against its collider with each job's fixture boxes (the world the renewal
/// floods against: the land's collider, every door open). Dropped, it finishes the job in
/// hand and its thread is joined.
pub struct TileWorker {
    jobs: Option<mpsc::Sender<(Work, Duration)>>,
    done: Mutex<mpsc::Receiver<TileBuilt>>,
    thread: Option<JoinHandle<()>>,
    /// How long the worker sleeps before each job: nothing, but in a test that makes it slow
    /// on purpose ([`TileWorker::slowed`]).
    delay: Duration,
}

impl TileWorker {
    /// A worker on its own thread, flooding against `collider` (the land's, with no fixture
    /// of its own: a job brings the boxes of its renewal's world).
    pub fn start(collider: Arc<Collider>) -> TileWorker {
        let (jobs, posted) = mpsc::channel::<(Work, Duration)>();
        let (finished, done) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("tiles".into())
            .spawn(move || {
                while let Ok((w, delay)) = posted.recv() {
                    if !delay.is_zero() {
                        std::thread::sleep(delay);
                    }
                    let world = FixtureWorld {
                        base: &*collider,
                        solids: &w.solids,
                    };
                    let roads: Option<&dyn Fn(f32, f32) -> bool> = match &w.roads {
                        Some(r) => Some(&**r),
                        None => None,
                    };
                    let land = Land {
                        world: &world,
                        ground: &*w.ground,
                        places: &w.places,
                        roads,
                    };
                    if finished.send(w.job.run(&land)).is_err() {
                        break;
                    }
                }
            })
            .expect("the tiles' worker starts");
        TileWorker {
            jobs: Some(jobs),
            done: Mutex::new(done),
            thread: Some(thread),
            delay: Duration::ZERO,
        }
    }

    /// The same worker, made slow on purpose: it sleeps `delay` before each job. A test's
    /// hook, to show that a slow worker changes no tick of the zone (the renewals wait).
    pub fn slowed(mut self, delay: Duration) -> TileWorker {
        self.delay = delay;
        self
    }

    pub(super) fn post(&self, work: Work) {
        self.jobs
            .as_ref()
            .expect("a running worker")
            .send((work, self.delay))
            .expect("the tiles' worker runs");
    }

    /// The results of the oldest job not yet taken, waited for if they are not finished; and
    /// how long the wait was (`None`: they were finished).
    pub(super) fn wait(&self) -> (TileBuilt, Option<Duration>) {
        let done = self.done.lock().expect("the worker's results");
        match done.try_recv() {
            Ok(built) => (built, None),
            Err(mpsc::TryRecvError::Empty) => {
                let started = Instant::now();
                let built = done.recv().expect("the tiles' worker stopped");
                (built, Some(started.elapsed()))
            }
            Err(mpsc::TryRecvError::Disconnected) => panic!("the tiles' worker stopped"),
        }
    }
}

impl Drop for TileWorker {
    fn drop(&mut self) {
        // Its loop ends with the job in hand once nothing more can be posted.
        drop(self.jobs.take());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
