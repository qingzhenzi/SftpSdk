use crate::{client::SftpClient, error::Result, types::FileEntry};
use tokio::fs;

pub struct Browser;

impl Browser {
    pub async fn list_remote(client: &SftpClient, path: &str) -> Result<Vec<FileEntry>> {
        client.readdir(path).await
    }

    pub async fn list_local(path: &str) -> Result<Vec<FileEntry>> {
        let mut out = Vec::new();
        let mut rd = fs::read_dir(path).await?;
        while let Some(e) = rd.next_entry().await? {
            let meta = e.metadata().await?;
            out.push(FileEntry {
                path: e.path().to_string_lossy().to_string(),
                name: e.file_name().to_string_lossy().to_string(),
                attrs: crate::types::FileAttributes {
                    size: meta.len(),
                    mtime: None,
                    atime: None,
                    uid: None,
                    gid: None,
                    perm: None,
                    is_dir: meta.is_dir(),
                },
            });
        }
        Ok(out)
    }
}
