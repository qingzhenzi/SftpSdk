use std::sync::Arc;

#[derive(Debug, Clone)]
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
