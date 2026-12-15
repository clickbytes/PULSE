//! One worker thread for the view calls, so a frame never waits for git. Every request carries a
//! generation number per kind; an answer for an older generation is dropped, so fast key presses
//! cannot show a stale record. The worker also skips requests that are already superseded.
use eframe::egui;
use pulse::view::{Inspector, QueueFilter, QueueView, RetroView, RevSpec, Revision, Session};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

pub type Answer<T> = Result<T, String>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Queue,
    Base,
    Inspect,
    Retro,
    Revisions,
}

pub const KINDS: [Kind; 5] = [
    Kind::Queue,
    Kind::Base,
    Kind::Inspect,
    Kind::Retro,
    Kind::Revisions,
];

pub enum Job {
    Queue(RevSpec, QueueFilter),
    Base(RevSpec),
    Inspect(RevSpec, String),
    Retro(RevSpec, String),
    Revisions,
}

#[allow(clippy::large_enum_variant)] // sent once per answer; boxing buys nothing
pub enum Done {
    Queue(Answer<QueueView>),
    Inspect(Answer<Inspector>),
    Retro(Answer<RetroView>),
    Revisions(Answer<Vec<Revision>>),
}

pub struct Resp {
    pub kind: Kind,
    pub done: Done,
}

enum Msg {
    Session(Session),
    Work { kind: Kind, gen: u64, job: Job },
}

struct Raw {
    kind: Kind,
    gen: u64,
    done: Done,
}

pub struct Worker {
    tx: Sender<Msg>,
    rx: Receiver<Raw>,
    gens: Arc<[AtomicU64; 5]>,
    ctx: Arc<Mutex<Option<egui::Context>>>,
}

fn compute(s: &Session, job: Job) -> (Kind, Done) {
    let e = |x: pulse::git::Error| x.to_string();
    match job {
        Job::Queue(r, f) => (Kind::Queue, Done::Queue(s.queue(&r, &f).map_err(e))),
        // The base queue (no filters) is a queue answer as well; the kind tells them apart.
        Job::Base(r) => (
            Kind::Base,
            Done::Queue(s.queue(&r, &QueueFilter::default()).map_err(e)),
        ),
        Job::Inspect(r, id) => (Kind::Inspect, Done::Inspect(s.inspect(&r, &id).map_err(e))),
        Job::Retro(r, id) => (
            Kind::Retro,
            Done::Retro(s.retro(&id, &r, &RevSpec::Head).map_err(e)),
        ),
        Job::Revisions => (Kind::Revisions, Done::Revisions(s.revisions().map_err(e))),
    }
}

impl Worker {
    pub fn spawn(session: Session) -> Worker {
        let (tx, wrx) = channel::<Msg>();
        let (wtx, rx) = channel::<Raw>();
        let gens: Arc<[AtomicU64; 5]> = Arc::new(Default::default());
        let ctx: Arc<Mutex<Option<egui::Context>>> = Arc::new(Mutex::new(None));
        let (g, c) = (gens.clone(), ctx.clone());
        std::thread::spawn(move || {
            let mut session = session;
            while let Ok(msg) = wrx.recv() {
                match msg {
                    Msg::Session(s) => session = s,
                    Msg::Work { kind, gen, job } => {
                        if gen < g[kind as usize].load(Ordering::SeqCst) {
                            continue; // superseded before it started
                        }
                        let (kind, done) = compute(&session, job);
                        if wtx.send(Raw { kind, gen, done }).is_err() {
                            return;
                        }
                        if let Some(ctx) = c.lock().unwrap().as_ref() {
                            ctx.request_repaint();
                        }
                    }
                }
            }
        });
        Worker { tx, rx, gens, ctx }
    }

    pub fn set_ctx(&self, ctx: &egui::Context) {
        let mut slot = self.ctx.lock().unwrap();
        if slot.is_none() {
            *slot = Some(ctx.clone());
        }
    }

    pub fn set_session(&self, s: Session) {
        let _ = self.tx.send(Msg::Session(s));
    }

    pub fn submit(&self, kind: Kind, job: Job) {
        let gen = self.gens[kind as usize].fetch_add(1, Ordering::SeqCst) + 1;
        let _ = self.tx.send(Msg::Work { kind, gen, job });
    }

    /// Makes every answer still on its way for `kind` stale.
    pub fn cancel(&self, kind: Kind) {
        self.gens[kind as usize].fetch_add(1, Ordering::SeqCst);
    }

    /// The next answer that is still wanted; stale ones are dropped.
    pub fn try_recv(&self) -> Option<Resp> {
        while let Ok(raw) = self.rx.try_recv() {
            if raw.gen == self.gens[raw.kind as usize].load(Ordering::SeqCst) {
                return Some(Resp {
                    kind: raw.kind,
                    done: raw.done,
                });
            }
        }
        None
    }
}
