use sftp_async::{SftpClient, SftpConfig, AuthMethod};

#[tokio::main]
async fn main() {
    let cfg = SftpConfig { host: "127.0.0.1".into(), port: 22, username: "user".into(), auth: AuthMethod::Password { password: "password".into() }, timeout_secs: None, known_host_fingerprint: None, known_host_alg: None };
    let client = SftpClient::connect(&cfg).await.expect("connect");
    let ver = client.protocol_version().await.expect("version");
    println!("SFTP version {}", ver);
}
