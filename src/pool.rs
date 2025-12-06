use crate::{config::SftpConfig, error::Result, client::SftpClient};
use std::sync::Arc;
use tokio::sync::{Semaphore, OwnedSemaphorePermit};

pub struct SftpPool {
    clients: Vec<SftpClient>,
    sem: Arc<Semaphore>,
}

impl SftpPool {
    pub async fn new(cfg: &SftpConfig, size: usize) -> Result<Self> {
        let mut clients = Vec::with_capacity(size);
        for _ in 0..size { clients.push(SftpClient::connect(cfg).await?); }
        Ok(Self { clients, sem: Arc::new(Semaphore::new(size)) })
    }

    pub async fn acquire(&self) -> Result<(SftpClient, OwnedSemaphorePermit)> {
        let permit = self.sem.clone().acquire_owned().await.map_err(|e| crate::error::SftpError::Other(e.to_string()))?;
        let idx = self.clients.len() - self.sem.available_permits();
        let client = self.clients[idx % self.clients.len()].clone();
        Ok((client, permit))
    }
}
