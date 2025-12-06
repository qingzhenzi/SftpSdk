use crate::{client::SftpClient, progress::ProgressListener};
use tokio::sync::{mpsc, Semaphore, OwnedSemaphorePermit};
use std::sync::Arc;
use tokio::task::JoinHandle;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct TransferItem {
    pub id: TransferId,
    pub local: String,
    pub remote: String,
    pub upload: bool,
    pub resume: bool,
    pub progress: Option<ProgressListener>,
}

pub type TransferId = Uuid;

pub struct TransferQueue {
    tx: mpsc::UnboundedSender<TransferItem>,
    _handle: JoinHandle<()>,
}

impl TransferQueue {
    pub fn start(concurrency: usize, client: SftpClient) -> Self {
        let (tx, mut rx) = mpsc::unbounded_channel();
        let sem = Arc::new(Semaphore::new(concurrency));
        let handle = tokio::spawn(async move {
            while let Some(item) = rx.recv().await {
                let permit = sem.clone().acquire_owned().await.unwrap();
                let c = client.clone();
                tokio::spawn(run_item(c, item, permit));
            }
        });
        Self { tx, _handle: handle }
    }

    pub fn enqueue(&self, mut item: TransferItem) -> TransferId {
        if item.id == Uuid::nil() { item.id = Uuid::new_v4(); }
        let id = item.id;
        let _ = self.tx.send(item);
        id
    }
}

async fn run_item(client: SftpClient, item: TransferItem, _permit: OwnedSemaphorePermit) {
    let _ = if item.upload { client.upload(&item.local, &item.remote, item.resume, item.progress.clone()).await } else { client.download(&item.remote, &item.local, item.resume, item.progress.clone()).await };
}
