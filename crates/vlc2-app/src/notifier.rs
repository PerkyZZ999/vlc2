//! The way back from a worker thread to a bridge on the Qt thread.

use crossbeam_channel::Sender;
use qtbridge::{QObjectHolder, QThreadHandle};

/// Hands a message to the Qt thread and has the bridge's drain method take it there.
pub struct Notifier<M> {
    tx: Sender<M>,
    wake: Box<dyn Fn() + Send + Sync>,
}

impl<M> Notifier<M> {
    /// `drain` runs on the Qt thread after each message, unless the bridge is gone by then.
    pub fn new<T: QObjectHolder + 'static>(tx: Sender<M>, bridge: QThreadHandle<T>, drain: fn(&mut T)) -> Self {
        Self { tx, wake: Box::new(move || bridge.invoke_mut(drain)) }
    }

    pub fn send(&self, message: M) {
        if self.tx.send(message).is_ok() {
            (self.wake)();
        }
    }
}
