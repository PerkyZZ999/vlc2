//! The way back from a worker thread to a bridge on the Qt thread.

use crossbeam_channel::Sender;
use qtbridge::QmlMethodInvoker;

/// Hands a message to the Qt thread and has the bridge's `pumpEvents` slot take it.
pub struct Notifier<M> {
    tx: Sender<M>,
    invoker: QmlMethodInvoker,
}

impl<M> Notifier<M> {
    pub fn new(tx: Sender<M>, invoker: QmlMethodInvoker) -> Self {
        Self { tx, invoker }
    }

    pub fn send(&self, message: M) {
        if self.tx.send(message).is_ok() {
            self.invoker.invoke_method("pumpEvents");
        }
    }
}
