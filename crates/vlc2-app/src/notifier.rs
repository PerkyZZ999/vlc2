//! The way back from a worker thread to a bridge on the Qt thread.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crossbeam_channel::Sender;
use qtbridge::{QObjectHolder, QThreadHandle};

/// Hands a message to the Qt thread and has the bridge's drain method take it there,
/// coalescing bursts into one Qt event-loop wakeup.
pub struct Notifier<M> {
    tx: Sender<M>,
    pending: Arc<AtomicBool>,
    wake: Arc<dyn Fn(Arc<AtomicBool>) + Send + Sync>,
}

impl<M> Clone for Notifier<M> {
    fn clone(&self) -> Self {
        Self { tx: self.tx.clone(), pending: Arc::clone(&self.pending), wake: Arc::clone(&self.wake) }
    }
}

impl<M> Notifier<M> {
    /// `drain` runs on the Qt thread after queued messages, unless the bridge is gone by then.
    pub fn new<T: QObjectHolder + 'static>(tx: Sender<M>, bridge: QThreadHandle<T>, drain: fn(&mut T)) -> Self {
        Self::with_waker(tx, move |pending| {
            bridge.invoke_mut(move |target| {
                // Re-arm before draining so a concurrent send can always arrange another turn.
                pending.store(false, Ordering::SeqCst);
                drain(target);
            });
        })
    }

    fn with_waker(tx: Sender<M>, wake: impl Fn(Arc<AtomicBool>) + Send + Sync + 'static) -> Self {
        Self { tx, pending: Arc::default(), wake: Arc::new(wake) }
    }

    pub fn send(&self, message: M) {
        if self.tx.send(message).is_ok() && !self.pending.swap(true, Ordering::SeqCst) {
            (self.wake)(Arc::clone(&self.pending));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossbeam_channel::unbounded;

    #[test]
    fn workers_share_a_wakeup_without_losing_messages() {
        let (tx, messages) = unbounded();
        let (wake, turns) = unbounded();
        let first = Notifier::with_waker(tx, move |pending| wake.send(pending).unwrap());
        let second = first.clone();
        first.send(1);
        second.send(2);
        let pending = turns.try_recv().unwrap();
        assert!(turns.is_empty());
        pending.store(false, Ordering::SeqCst);
        assert_eq!(messages.try_iter().collect::<Vec<_>>(), [1, 2]);

        second.send(3);
        turns.try_recv().unwrap().store(false, Ordering::SeqCst);
        assert_eq!(messages.try_recv(), Ok(3));
        drop(messages);
        first.send(4);
        assert!(turns.is_empty());
    }
}
