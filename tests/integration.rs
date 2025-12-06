use std::env;
use sftp_async::{SftpClient, SftpConfig, AuthMethod};

#[tokio::test]
async fn connect_if_env() {
    let host = match env::var("SFTP_TEST_HOST") { Ok(v) => v, Err(_) => return };
    let user = env::var("SFTP_TEST_USER").unwrap();
    let pass = env::var("SFTP_TEST_PASS").unwrap();
    let cfg = SftpConfig { host, port: env::var("SFTP_TEST_PORT").ok().and_then(|s| s.parse().ok()).unwrap_or(22), username: user, auth: AuthMethod::Password { password: pass }, timeout_secs: None, known_host_fingerprint: env::var("SFTP_TEST_FP").ok(), known_host_alg: env::var("SFTP_TEST_FP_ALG").ok() };
    let client = SftpClient::connect(&cfg).await.unwrap();
    let _ = client.protocol_version().await.unwrap();
}
