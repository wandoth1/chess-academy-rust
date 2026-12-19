//! Slow work done on another thread, so the window keeps responding.

use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::thread;

pub struct Job<T>(Receiver<T>);

pub enum JobState<T> {
    Running,
    Done(T),
    /// The thread ended without a result.
    Failed,
}

impl<T: Send + 'static> Job<T> {
    pub fn start(work: impl FnOnce() -> T + Send + 'static) -> Self {
        let (tx, rx) = channel();
        thread::spawn(move || {
            // Nobody listens any more if the game moved on meanwhile.
            let _ = tx.send(work());
        });
        Self(rx)
    }

    /// Takes the finished result out of `slot`, leaving it empty once the thread has ended.
    pub fn poll(slot: &mut Option<Self>) -> Option<JobState<T>> {
        let state = match slot.as_ref()?.0.try_recv() {
            Ok(result) => JobState::Done(result),
            Err(TryRecvError::Empty) => return Some(JobState::Running),
            Err(TryRecvError::Disconnected) => JobState::Failed,
        };
        *slot = None;
        Some(state)
    }
}
