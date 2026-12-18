use super::*;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};

struct Job {
    stop: Arc<AtomicBool>,
    rx: mpsc::Receiver<(PathBuf, Result<Summary>)>,
}

impl Drop for Job {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}

#[derive(Default)]
pub(super) struct Scan {
    job: Option<Job>,
    pub results: BTreeMap<PathBuf, Result<Summary>>,
}

impl Scan {
    pub fn running(&self) -> bool {
        self.job.is_some()
    }

    // Superseding a scan drops its only receiver. An old scan can never publish
    // into the new generation, even for the same locator and manifest.
    pub fn refresh(&mut self, entries: &[Entry]) {
        *self = Self::default();
        let approved: Vec<_> = entries.iter().filter_map(Entry::get).cloned().collect();
        if approved.is_empty() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        self.job = Some(Job {
            stop: stop.clone(),
            rx,
        });
        std::thread::spawn(move || {
            for reg in approved {
                if stop.load(Ordering::Acquire) {
                    break;
                }
                let row = (reg.path().to_owned(), reg.check());
                if tx.send(row).is_err() {
                    break;
                }
            }
        });
    }

    pub fn poll(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.job else {
            return;
        };
        loop {
            match job.rx.try_recv() {
                Ok((key, status)) => {
                    self.results.insert(key, status);
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.job = None;
                    return;
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(50));
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn superseded_and_removed_scans_cannot_publish_into_the_next_generation() {
        let (tx, rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let mut scan = Scan {
            job: Some(Job {
                rx,
                stop: stop.clone(),
            }),
            ..Default::default()
        };
        tx.send((PathBuf::from("first"), Err(Error("outdated".into()))))
            .unwrap();
        scan.refresh(&[]);
        assert!(stop.load(Ordering::Acquire));
        assert!(tx
            .send((PathBuf::from("second"), Err(Error("late".into()))))
            .is_err());
        scan.poll(&egui::Context::default());
        assert!(scan.results.is_empty());
    }
}
