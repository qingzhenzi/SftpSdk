use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SftpConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub auth: AuthMethod,
    pub timeout_secs: Option<u64>,
    #[serde(default)]
    pub known_host_fingerprint: Option<String>,
    #[serde(default)]
    pub known_host_alg: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AuthMethod {
    Password { password: String },
    KeyFile { private_key: String, passphrase: Option<String> },
}
