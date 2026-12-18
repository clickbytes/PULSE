use super::*;
use std::sync::{
    atomic::{AtomicBool, Ordering::Relaxed},
    mpsc::{self, Receiver, TryRecvError},
    Weak,
};

const INLINE_BODY_BYTES: usize = 128 * 1024;
const INLINE_SAMPLE_IDS: usize = 4096;
const INLINE_ROWS: usize = 128;

#[derive(Default)]
pub(super) struct Search {
    result: Option<(Key, std::result::Result<Hits, ()>)>,
    work: Option<Work>,
}

pub(in crate::solution) enum Status<'a> {
    Searching,
    Unavailable,
    Ready(&'a Hits),
}

pub(in crate::solution) struct Hits {
    pub documents: Vec<String>,
    pub experiments: Vec<ExperimentHit>,
}

struct Key {
    workspace: Weak<SolutionView>,
    node: String,
    query: String,
}

struct Work {
    key: Key,
    cancel: Arc<AtomicBool>,
    rx: Receiver<Option<Hits>>,
}

impl Drop for Work {
    fn drop(&mut self) {
        self.cancel.store(true, Relaxed);
    }
}

impl Key {
    fn new(w: &Arc<SolutionView>, node: &str, query: &str) -> Self {
        Self {
            workspace: Arc::downgrade(w),
            node: node.into(),
            query: query.into(),
        }
    }

    fn matches(&self, w: &Arc<SolutionView>, node: &str, query: &str) -> bool {
        self.workspace.as_ptr() == Arc::as_ptr(w) && self.node == node && self.query == query
    }
}

impl Search {
    pub(super) fn poll(
        &mut self,
        ctx: &egui::Context,
        w: &Arc<SolutionView>,
        node: &str,
        query: &str,
    ) -> Status<'_> {
        if let Some(work) = &self.work {
            let current = work.key.matches(w, node, query);
            if !current {
                work.cancel.store(true, Relaxed);
            }
            let answer = match work.rx.try_recv() {
                Ok(answer) => Some(answer.map(Ok)),
                Err(TryRecvError::Disconnected) => Some(Some(Err(()))),
                Err(TryRecvError::Empty) => None,
            };
            if let Some(answer) = answer {
                self.work = None;
                if let Some(answer) = answer.filter(|_| current) {
                    self.result = Some((Key::new(w, node, query), answer));
                }
            }
        }
        let cached = self
            .result
            .as_ref()
            .is_some_and(|(key, _)| key.matches(w, node, query));
        if !cached {
            self.result = None;
            if self.work.is_none() {
                let key = Key::new(w, node, query);
                if inline(w, query) {
                    self.result = Some((
                        key,
                        Ok(collect(w, node, query, &AtomicBool::new(false)).unwrap()),
                    ));
                } else {
                    let ctx = ctx.clone();
                    let w = Arc::clone(w);
                    let node = node.to_owned();
                    let query = query.to_owned();
                    let cancel = Arc::new(AtomicBool::new(false));
                    let stop = Arc::clone(&cancel);
                    let (tx, rx) = mpsc::sync_channel(1);
                    match std::thread::Builder::new()
                        .name("pulse-browser-search".into())
                        .spawn(move || {
                            let answer = collect(&w, &node, &query, &stop);
                            let _ = tx.send(answer);
                            ctx.request_repaint();
                        }) {
                        Ok(_) => self.work = Some(Work { key, cancel, rx }),
                        Err(_) => self.result = Some((key, Err(()))),
                    }
                }
            }
        }
        match &self.result {
            Some((_, Ok(result))) => Status::Ready(result),
            Some((_, Err(()))) => Status::Unavailable,
            None => {
                // Also poll if the worker exited before sending a repaint.
                ctx.request_repaint_after(std::time::Duration::from_millis(25));
                Status::Searching
            }
        }
    }
}

fn inline(w: &SolutionView, query: &str) -> bool {
    if w.manifest.nodes.len() > INLINE_ROWS
        || w.view.documents.len() > INLINE_ROWS
        || w.manifest.experiments.len() > INLINE_ROWS
        || query.len() > INLINE_BODY_BYTES
    {
        return false;
    }
    let body_bytes = w
        .view
        .documents
        .iter()
        .try_fold(0usize, |total, (key, doc)| {
            let bytes = total
                .saturating_add(key.len())
                .saturating_add(doc.raw.len());
            (bytes <= INLINE_BODY_BYTES).then_some(bytes)
        });
    let text = query.trim();
    let mut rows = 0usize;
    let mut samples = 0usize;
    for experiment in w.view.experiments.values() {
        let relevant = !text.is_empty() && experiment.evaluation.samples.contains_key(text);
        rows = rows.saturating_add(experiment.evaluation.views.len());
        if rows > INLINE_ROWS {
            return false;
        }
        if relevant {
            for view in experiment.evaluation.views.values() {
                samples = samples.saturating_add(view.ids.len());
                if samples > INLINE_SAMPLE_IDS {
                    return false;
                }
            }
        }
    }
    query.is_empty() || body_bytes.is_some()
}

fn collect(w: &SolutionView, node: &str, query: &str, stop: &AtomicBool) -> Option<Hits> {
    let scope = w.manifest.scope(node);
    let documents = w.view.search_while(&scope, query, || !stop.load(Relaxed))?;
    let experiments = discovery::search(w, &scope, query, stop)?;
    Some(Hits {
        documents,
        experiments,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_work(
        w: &Arc<SolutionView>,
        node: &str,
        query: &str,
    ) -> (Search, mpsc::SyncSender<Option<Hits>>, Arc<AtomicBool>) {
        let cancel = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::sync_channel(1);
        let search = Search {
            result: None,
            work: Some(Work {
                key: Key::new(w, node, query),
                cancel: cancel.clone(),
                rx,
            }),
        };
        (search, tx, cancel)
    }

    #[test]
    fn stale_answers_never_replace_a_new_query_scope_or_workspace() {
        let ctx = egui::Context::default();
        let original: Arc<SolutionView> = super::super::tests::demo().into();
        let replacement: Arc<SolutionView> = super::super::tests::demo().into();
        for (window, scope, query) in [
            (&original, "program", "current"),
            (&original, "replication", "old"),
            (&replacement, "program", "old"),
        ] {
            let (mut search, tx, cancel) = fake_work(&original, "program", "old");
            assert!(matches!(
                search.poll(&ctx, window, scope, query),
                Status::Searching
            ));
            assert!(cancel.load(Relaxed));
            tx.send(Some(Hits {
                documents: vec!["stale".into()],
                experiments: Vec::new(),
            }))
            .unwrap();
            let Status::Ready(hits) = search.poll(&ctx, window, scope, query) else {
                panic!("latest small request should be ready");
            };
            assert_eq!(
                hits.documents,
                window.view.search(&window.manifest.scope(scope), query)
            );
        }
    }

    #[test]
    fn reverting_a_cancelled_query_restarts_it_and_dropping_search_cancels_work() {
        let ctx = egui::Context::default();
        let original: Arc<SolutionView> = super::super::tests::demo().into();
        let (mut search, tx, cancel) = fake_work(&original, "program", "C-0013");
        assert!(matches!(
            search.poll(&ctx, &original, "program", "different"),
            Status::Searching
        ));
        tx.send(None).unwrap();
        let Status::Ready(hits) = search.poll(&ctx, &original, "program", "C-0013") else {
            panic!("reverted query should complete after cancellation");
        };
        assert_eq!(
            hits.documents,
            original
                .view
                .search(&original.manifest.scope("program"), "C-0013")
        );
        assert!(cancel.load(Relaxed));

        let (search, _tx, cancel) = fake_work(&original, "program", "C-0013");
        drop(search);
        assert!(cancel.load(Relaxed));
    }
}
