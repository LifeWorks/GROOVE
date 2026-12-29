//! Single-owner background jobs. Dropping a read signals cancellation. The
//! execution manager retains its job until every child has been joined.
use eframe::egui::Context;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, TryRecvError},
    },
    thread,
};

pub type Result<T> = std::result::Result<T, String>;

pub struct Task<T> {
    pub label: &'static str,
    stop: Arc<AtomicBool>,
    rx: Receiver<Result<T>>,
}

impl<T: Send + 'static> Task<T> {
    pub fn start(
        ctx: &Context,
        label: &'static str,
        work: impl FnOnce(&AtomicBool) -> Result<T> + Send + 'static,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let signal = Arc::clone(&stop);
        let ctx = ctx.clone();
        thread::spawn(move || {
            let _ = tx.send(work(&signal));
            ctx.request_repaint();
        });
        Self { label, stop, rx }
    }
    pub fn poll(&self) -> Option<Result<T>> {
        match self.rx.try_recv() {
            Ok(v) => Some(v),
            Err(TryRecvError::Empty) => None,
            Err(_) => Some(Err(format!(
                "{} worker stopped. Review the files and retry.",
                self.label
            ))),
        }
    }
    pub fn cancel(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}
impl<T> Drop for Task<T> {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}
pub fn stopped(flag: &AtomicBool) -> bool {
    flag.load(Ordering::Relaxed)
}
pub fn check(flag: &AtomicBool) -> Result<()> {
    if stopped(flag) {
        Err("Loading cancelled".into())
    } else {
        Ok(())
    }
}
pub fn io(e: std::io::Error) -> String {
    e.to_string()
}
