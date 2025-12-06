use crate::{config::SftpConfig, error::Result};
use parking_lot::Mutex;
use russh::client;
use russh::client::Handle;
use std::sync::Arc;
use russh_keys::{load_secret_key, key::PrivateKeyWithHashAlg, ssh_key};
use async_trait::async_trait;

pub struct ClientHandler {
    pub expected_fp: Option<String>,
    pub expected_alg: ssh_key::HashAlg,
}

#[async_trait]
impl client::Handler for ClientHandler {
    type Error = crate::error::SftpError;
    async fn check_server_key(&mut self, server_public_key: &ssh_key::PublicKey) -> std::result::Result<bool, Self::Error> {
        let fp = ssh_key::Fingerprint::new(self.expected_alg, server_public_key.key_data());
        let fp_str = fp.to_string();
        println!("check_server_key: computed={} expected={:?}", fp_str, self.expected_fp);
        if let Some(exp0) = &self.expected_fp {
            let exp = exp0.trim();
            if exp.is_empty() {
                println!("check_server_key: empty expected fingerprint, accepting");
                return Ok(true);
            }
            let ok = if exp.contains(":") { fp_str == exp } else { fp_str.split(':').nth(1) == Some(exp) };
            println!("check_server_key: match={}", ok);
            return Ok(ok);
        }
        println!("check_server_key: no expected fingerprint, accepting");
        Ok(true)
    }
}

pub struct SessionCtx {
    pub handle: Arc<Handle<ClientHandler>>,
    pub sftp: Arc<russh_sftp::client::SftpSession>,
}

pub type SharedSession = Arc<Mutex<SessionCtx>>;

pub async fn connect(cfg: &SftpConfig) -> Result<SharedSession> {
    let fut = async {
        let config = russh::client::Config::default();
        let sh = ClientHandler {
            expected_fp: cfg.known_host_fingerprint.clone(),
            expected_alg: match cfg.known_host_alg.as_deref() { Some("SHA512") => ssh_key::HashAlg::Sha512, _ => ssh_key::HashAlg::Sha256 },
        };
        let addr = (cfg.host.as_str(), cfg.port);
        let mut handle = russh::client::connect(Arc::new(config), addr, sh)
            .await
            .map_err(|e| crate::error::SftpError::Other(e.to_string()))?;
        let auth_ok = match &cfg.auth {
            crate::config::AuthMethod::Password { password } => handle
                .authenticate_password(&cfg.username, password)
                .await
                .map_err(|e| crate::error::SftpError::Other(e.to_string()))?,
            crate::config::AuthMethod::KeyFile { private_key, passphrase } => {
                let kp = load_secret_key(std::path::Path::new(private_key), passphrase.as_deref())
                    .map_err(|e| crate::error::SftpError::Other(e.to_string()))?;
                let kp_alg = PrivateKeyWithHashAlg::new(Arc::new(kp), Some(ssh_key::HashAlg::Sha256))
                    .map_err(|e| crate::error::SftpError::Other(e.to_string()))?;
                handle
                    .authenticate_publickey(&cfg.username, kp_alg)
                    .await
                    .map_err(|e| crate::error::SftpError::Other(e.to_string()))?
            }
        };
        if !auth_ok { return Err(crate::error::SftpError::Permission("Authentication failed".into())); }
        let chan = handle
            .channel_open_session()
            .await
            .map_err(|e| crate::error::SftpError::Other(e.to_string()))?;
        chan
            .request_subsystem(true, "sftp")
            .await
            .map_err(|e| crate::error::SftpError::Other(e.to_string()))?;
        let sftp = russh_sftp::client::SftpSession::new(chan.into_stream())
            .await
            .map_err(|e| crate::error::SftpError::Other(e.to_string()))?;
        Ok(Arc::new(Mutex::new(SessionCtx { handle: Arc::new(handle), sftp: Arc::new(sftp) })))
    };
    if let Some(t) = cfg.timeout_secs { tokio::time::timeout(std::time::Duration::from_secs(t), fut).await.map_err(|_| crate::error::SftpError::Timeout)? } else { fut.await }
}
