use std::sync::Arc;
use serde::Serialize;
use tokio::sync::mpsc;

#[derive(Debug, Clone, Serialize)]
pub struct ProgressEvent {
    pub transferred: u64,
}

#[derive(Clone)]
pub struct ProgressListener(Arc<dyn Fn(u64) + Send + Sync>);

impl std::fmt::Debug for ProgressListener {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "ProgressListener(..)") }
}

impl ProgressListener {
    pub fn new<F>(f: F) -> Self where F: Fn(u64) + Send + Sync + 'static { Self(Arc::new(f)) }
    pub fn emit(&self, transferred: u64) { (self.0)(transferred); }
}

pub fn channel_listener() -> (ProgressListener, mpsc::UnboundedReceiver<ProgressEvent>) {
    let (tx, rx) = mpsc::unbounded_channel();
    let listener = ProgressListener::new(move |transferred| {
        let _ = tx.send(ProgressEvent { transferred });
    });
    (listener, rx)
}
