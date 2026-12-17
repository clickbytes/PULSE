//! One worker thread for the view calls, so a frame never waits for git. Every request carries a
//! generation number per kind; an answer for an older generation is dropped, so fast key presses
//! cannot show a stale record. The worker also skips requests that are already superseded.
use eframe::egui;
use pulse::view::{
    GraphView, Inspector, Outline, QueueFilter, QueueView, RetroView, RevSpec, Revision, Session,
};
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
    Head,
    Outline,
    Graph,
    /// The Inspector answer of a record tab (one at a time; the tabs are loaded in turn).
    Record,
}

pub const KINDS: [Kind; 9] = [
    Kind::Queue,
    Kind::Base,
    Kind::Inspect,
    Kind::Retro,
    Kind::Revisions,
    Kind::Head,
    Kind::Outline,
    Kind::Graph,
    Kind::Record,
];

pub enum Job {
    Queue(RevSpec, QueueFilter),
    Base(RevSpec),
    Inspect(RevSpec, String),
    Retro(RevSpec, String),
    Revisions,
    /// Resolves HEAD again, to tell the reader that it moved.
    Head,
    /// Every record of a revision, grouped by kind, for the Explorer (docs/SHELL.md S3).
    Outline(RevSpec),
    /// The declared links around one record, for the Relations tab: revision, id, hops.
    Graph(RevSpec, String, usize),
    /// The Inspector of a record tab: revision, id.
    InspectTab(RevSpec, String),
    /// Panics inside the worker; lets a test prove a panic becomes an error answer.
    #[doc(hidden)]
    TestPanic,
    /// Keeps the worker busy for this many milliseconds; lets a test prove that closing the
    /// window waits for the thread that holds the repository.
    #[doc(hidden)]
    TestSleep(u64),
}

#[allow(clippy::large_enum_variant)] // sent once per answer; boxing buys nothing
pub enum Done {
    Queue(Answer<QueueView>),
    Inspect(Answer<Inspector>),
    Retro(Answer<RetroView>),
    Revisions(Answer<Vec<Revision>>),
    Head(Answer<String>),
    Outline(Answer<Outline>),
    Graph(Answer<GraphView>),
}

pub struct Resp {
    pub kind: Kind,
    pub done: Done,
}

enum Msg {
    Quit,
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
    gens: Arc<[AtomicU64; KINDS.len()]>,
    ctx: Arc<Mutex<Option<egui::Context>>>,
    /// The thread, and a signal sent when it has ended (std's `join` has no timeout).
    thread: Option<std::thread::JoinHandle<()>>,
    done: Receiver<()>,
}

/// What an answer of this kind looks like when the call failed.
fn failed(kind: Kind, msg: String) -> Done {
    match kind {
        Kind::Queue | Kind::Base => Done::Queue(Err(msg)),
        Kind::Inspect | Kind::Record => Done::Inspect(Err(msg)),
        Kind::Retro => Done::Retro(Err(msg)),
        Kind::Revisions => Done::Revisions(Err(msg)),
        Kind::Head => Done::Head(Err(msg)),
        Kind::Outline => Done::Outline(Err(msg)),
        Kind::Graph => Done::Graph(Err(msg)),
    }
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
        Job::Head => (Kind::Head, Done::Head(s.git().commit("HEAD").map_err(e))),
        Job::Outline(r) => (Kind::Outline, Done::Outline(s.outline(&r).map_err(e))),
        Job::Graph(r, id, hops) => (Kind::Graph, Done::Graph(s.graph(&r, &id, hops).map_err(e))),
        Job::InspectTab(r, id) => (Kind::Record, Done::Inspect(s.inspect(&r, &id).map_err(e))),
        Job::TestPanic => panic!("test panic in a view call"),
        Job::TestSleep(ms) => {
            std::thread::sleep(std::time::Duration::from_millis(ms));
            (Kind::Head, Done::Head(Err("slept".into())))
        }
    }
}

impl Worker {
    pub fn spawn(session: Session) -> Worker {
        let (tx, wrx) = channel::<Msg>();
        let (wtx, rx) = channel::<Raw>();
        let gens: Arc<[AtomicU64; KINDS.len()]> = Arc::new(Default::default());
        let ctx: Arc<Mutex<Option<egui::Context>>> = Arc::new(Mutex::new(None));
        let (g, c) = (gens.clone(), ctx.clone());
        let (done_tx, done) = channel::<()>();
        let thread = std::thread::spawn(move || {
            let mut session = session;
            while let Ok(msg) = wrx.recv() {
                match msg {
                    Msg::Quit => return,
                    Msg::Session(s) => session = s,
                    Msg::Work { kind, gen, job } => {
                        if gen < g[kind as usize].load(Ordering::SeqCst) {
                            continue; // superseded before it started
                        }
                        // A panic in a view call becomes an error answer for this request; the
                        // thread lives on.
                        let done =
                            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                compute(&session, job)
                            })) {
                                Ok((_, done)) => done,
                                Err(p) => {
                                    let m = p
                                        .downcast_ref::<&str>()
                                        .map(|s| s.to_string())
                                        .or_else(|| p.downcast_ref::<String>().cloned())
                                        .unwrap_or_else(|| "unknown panic".into());
                                    failed(kind, format!("internal error in {kind:?}: {m}"))
                                }
                            };
                        if wtx.send(Raw { kind, gen, done }).is_err() {
                            return;
                        }
                        if let Some(ctx) = c.lock().unwrap().as_ref() {
                            ctx.request_repaint();
                        }
                    }
                }
            }
            // The session (and the `git cat-file` reader it holds) goes before the signal.
            drop(session);
            let _ = done_tx.send(());
        });
        Worker {
            tx,
            rx,
            gens,
            ctx,
            thread: Some(thread),
            done,
        }
    }

    /// Ends the thread and waits for it, at most `timeout`, so that the repository it held is
    /// released when this returns (on Windows a running `git` child keeps the folder in use). A
    /// thread that is still busy after the timeout is left to finish on its own.
    pub fn shutdown(mut self, timeout: std::time::Duration) {
        let _ = self.tx.send(Msg::Quit);
        let ended = match self.done.recv_timeout(timeout) {
            Ok(()) => true,
            // The sender went away without a signal: the thread ended (a panic outside a view call).
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => true,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => false,
        };
        if let Some(t) = self.thread.take() {
            if ended {
                let _ = t.join();
            }
        }
    }

    pub fn set_ctx(&self, ctx: &egui::Context) {
        let mut slot = self.ctx.lock().unwrap();
        if slot.is_none() {
            *slot = Some(ctx.clone());
        }
    }

    /// Ends the thread (tests of the disconnect path).
    pub fn quit(&self) {
        let _ = self.tx.send(Msg::Quit);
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
    pub fn poll(&self) -> Poll {
        loop {
            match self.rx.try_recv() {
                Ok(raw) => {
                    if raw.gen == self.gens[raw.kind as usize].load(Ordering::SeqCst) {
                        return Poll::Answer(Resp {
                            kind: raw.kind,
                            done: raw.done,
                        });
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => return Poll::Empty,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => return Poll::Stopped,
            }
        }
    }
}

#[allow(clippy::large_enum_variant)] // one value per poll; boxing buys nothing
pub enum Poll {
    Answer(Resp),
    Empty,
    /// The worker thread is gone; no answer will ever come.
    Stopped,
}
