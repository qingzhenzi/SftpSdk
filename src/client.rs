use crate::{config::SftpConfig, error::Result, progress::ProgressListener, session::SharedSession, types::{FileAttributes, FileEntry}};
use chrono::TimeZone;
use tokio::io::{AsyncReadExt, AsyncWriteExt, AsyncSeekExt};
use sha2::{Digest, Sha256};
use russh_sftp::protocol::{FileAttributes as RsFileAttributes, OpenFlags};

#[derive(Clone)]
pub struct SftpClient {
    session: SharedSession,
}

impl SftpClient {
    pub async fn connect(cfg: &SftpConfig) -> Result<Self> {
        let session = crate::session::connect(cfg).await?;
        Ok(Self { session })
    }

    pub async fn protocol_version(&self) -> Result<u32> {
        Ok(3)
    }

    pub async fn stat(&self, path: &str) -> Result<FileAttributes> {
        let path = path.to_string();
        let sftp = {
            let sess = self.session.lock();
            sess.sftp.clone()
        };
        let st = sftp.metadata(&path).await.map_err(|e| crate::error::SftpError::Other(format!("{e:?}")))?;
        Ok(FileAttributes {
            size: st.size.unwrap_or(0),
            mtime: st.mtime.and_then(|t| chrono::Utc.timestamp_opt(t as i64, 0).single()),
            atime: st.atime.and_then(|t| chrono::Utc.timestamp_opt(t as i64, 0).single()),
            uid: st.uid,
            gid: st.gid,
            perm: st.permissions,
            is_dir: st.is_dir(),
        })
    }

    pub async fn mkdir(&self, path: &str, mode: i32) -> Result<()> {
        let path = path.to_string();
        let sftp = {
            let sess = self.session.lock();
            sess.sftp.clone()
        };
        sftp.create_dir(&path).await.map_err(|e| crate::error::SftpError::Other(format!("{e:?}")))?;
        self.chmod(&path, mode as u32).await?;
        Ok(())
    }

    pub async fn rmdir(&self, path: &str) -> Result<()> {
        let path = path.to_string();
        let sftp = {
            let sess = self.session.lock();
            sess.sftp.clone()
        };
        sftp.remove_dir(&path).await.map_err(|e| crate::error::SftpError::Other(format!("{e:?}")))?;
        Ok(())
    }

    pub async fn readdir(&self, path: &str) -> Result<Vec<FileEntry>> {
        let path = path.to_string();
        let sftp = {
            let sess = self.session.lock();
            sess.sftp.clone()
        };
        let names = sftp.read_dir(&path).await.map_err(|e| crate::error::SftpError::Other(format!("{e:?}")))?;
        let mut entries = Vec::new();
        for name in names {
            let name_str = name.file_name();
            let full = format!("{}/{}", path, name_str);
            let st = sftp.metadata(&full).await.map_err(|e| crate::error::SftpError::Other(format!("{e:?}")))?;
            let attrs = FileAttributes {
                size: st.size.unwrap_or(0),
                mtime: st.mtime.and_then(|t| chrono::Utc.timestamp_opt(t as i64, 0).single()),
                atime: st.atime.and_then(|t| chrono::Utc.timestamp_opt(t as i64, 0).single()),
                uid: st.uid,
                gid: st.gid,
                perm: st.permissions,
                is_dir: st.is_dir(),
            };
            entries.push(FileEntry { path: full.clone(), name: name_str, attrs });
        }
        Ok(entries)
    }

    pub async fn chmod(&self, path: &str, mode: u32) -> Result<()> {
        let path = path.to_string();
        let sftp = {
            let sess = self.session.lock();
            sess.sftp.clone()
        };
        let mut attrs = RsFileAttributes::empty();
        attrs.permissions = Some(mode);
        sftp.set_metadata(&path, attrs).await.map_err(|e| crate::error::SftpError::Other(format!("{e:?}")))?;
        Ok(())
    }

    pub async fn chown(&self, path: &str, uid: u32, gid: u32) -> Result<()> {
        let path = path.to_string();
        let sftp = {
            let sess = self.session.lock();
            sess.sftp.clone()
        };
        let mut attrs = RsFileAttributes::empty();
        attrs.uid = Some(uid);
        attrs.gid = Some(gid);
        sftp.set_metadata(&path, attrs).await.map_err(|e| crate::error::SftpError::Other(format!("{e:?}")))?;
        Ok(())
    }

    pub async fn upload(&self, local: &str, remote: &str, resume: bool, progress: Option<ProgressListener>) -> Result<()> {
        let local = local.to_string();
        let remote = remote.to_string();
        let mut lf = tokio::fs::File::open(&local).await.map_err(crate::error::SftpError::Io)?;
        let sftp = {
            let sess = self.session.lock();
            sess.sftp.clone()
        };
        let local_size = lf.metadata().await.map_err(crate::error::SftpError::Io)?.len();
        let mut offset = 0u64;
        if resume {
            if let Ok(st) = sftp.metadata(&remote).await {
                if let Some(sz) = st.size { offset = sz; }
            }
        }
        if offset > local_size {
            return Err(crate::error::SftpError::Invalid("远端文件大于本地文件，无法续传".to_string()));
        }
        if offset > 0 {
            lf.seek(std::io::SeekFrom::Start(offset)).await.map_err(crate::error::SftpError::Io)?;
        }
        let mut rf = if resume && offset > 0 {
            sftp.open_with_flags(&remote, OpenFlags::WRITE).await.map_err(|e| crate::error::SftpError::Other(format!("{e:?}")))?
        } else {
            sftp.open_with_flags(&remote, OpenFlags::CREATE | OpenFlags::TRUNCATE | OpenFlags::WRITE).await.map_err(|e| crate::error::SftpError::Other(format!("{e:?}")))?
        };
        if offset > 0 {
            rf.seek(std::io::SeekFrom::Start(offset)).await.map_err(crate::error::SftpError::Io)?;
        }
        let mut buf = vec![0u8; 1024 * 64];
        let mut transferred = offset;
        loop {
            let n = lf.read(&mut buf).await.map_err(crate::error::SftpError::Io)?;
            if n == 0 { break; }
            rf.write_all(&buf[..n]).await.map_err(crate::error::SftpError::Io)?;
            transferred += n as u64;
            if let Some(cb) = &progress { cb.emit(transferred); }
        }
        Ok(())
    }

    pub async fn download(&self, remote: &str, local: &str, resume: bool, progress: Option<ProgressListener>) -> Result<()> {
        let remote = remote.to_string();
        let local = local.to_string();
        let sftp = {
            let sess = self.session.lock();
            sess.sftp.clone()
        };
        let mut rf = sftp.open(&remote).await.map_err(|e| crate::error::SftpError::Other(format!("{e:?}")))?;
        let mut lf = if resume && std::path::Path::new(&local).exists() {
            let mut f = tokio::fs::OpenOptions::new().create(true).write(true).read(true).append(true).open(&local).await.map_err(crate::error::SftpError::Io)?;
            let sz = f.metadata().await.map_err(crate::error::SftpError::Io)?.len();
            rf.seek(std::io::SeekFrom::Start(sz)).await.map_err(crate::error::SftpError::Io)?;
            f.seek(std::io::SeekFrom::Start(sz)).await.map_err(crate::error::SftpError::Io)?;
            f
        } else {
            tokio::fs::OpenOptions::new().create(true).write(true).truncate(true).open(&local).await.map_err(crate::error::SftpError::Io)?
        };
        let mut buf = vec![0u8; 1024 * 64];
        let mut transferred = lf.metadata().await.map_err(crate::error::SftpError::Io)?.len();
        loop {
            let n = rf.read(&mut buf).await.map_err(crate::error::SftpError::Io)?;
            if n == 0 { break; }
            lf.write_all(&buf[..n]).await.map_err(crate::error::SftpError::Io)?;
            transferred += n as u64;
            if let Some(cb) = &progress { cb.emit(transferred); }
        }
        Ok(())
    }

    pub async fn exists(&self, path: &str) -> Result<bool> {
        let path = path.to_string();
        let sftp = {
            let sess = self.session.lock();
            sess.sftp.clone()
        };
        match sftp.metadata(&path).await {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    pub async fn rename(&self, old: &str, new: &str) -> Result<()> {
        let old = old.to_string();
        let new = new.to_string();
        let sftp = {
            let sess = self.session.lock();
            sess.sftp.clone()
        };
        sftp.rename(&old, &new).await.map_err(|e| crate::error::SftpError::Other(format!("{e:?}")))?;
        Ok(())
    }

    pub async fn remove_file(&self, path: &str) -> Result<()> {
        let path = path.to_string();
        let sftp = {
            let sess = self.session.lock();
            sess.sftp.clone()
        };
        sftp.remove_file(&path).await.map_err(|e| crate::error::SftpError::Other(format!("{e:?}")))?;
        Ok(())
    }

    pub async fn sha256_remote(&self, remote: &str) -> Result<String> {
        let remote = remote.to_string();
        let sftp = {
            let sess = self.session.lock();
            sess.sftp.clone()
        };
        let mut rf = sftp.open(&remote).await.map_err(|e| crate::error::SftpError::Other(format!("{e:?}")))?;
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; 1024 * 64];
        loop {
            let n = rf.read(&mut buf).await.map_err(crate::error::SftpError::Io)?;
            if n == 0 { break; }
            hasher.update(&buf[..n]);
        }
        let digest = hasher.finalize();
        Ok(hex::encode(digest))
    }

    pub async fn sha256_local(&self, path: &str) -> Result<String> {
        let mut f = tokio::fs::File::open(path).await.map_err(crate::error::SftpError::Io)?;
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; 1024 * 64];
        loop {
            let n = f.read(&mut buf).await.map_err(crate::error::SftpError::Io)?;
            if n == 0 { break; }
            hasher.update(&buf[..n]);
        }
        let digest = hasher.finalize();
        Ok(hex::encode(digest))
    }

    pub async fn verify_sha256_remote(&self, remote: &str, expected_hex: &str) -> Result<bool> {
        let got = self.sha256_remote(remote).await?;
        Ok(got.eq_ignore_ascii_case(expected_hex))
    }
}
