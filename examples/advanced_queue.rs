use sftp_async::{SftpClient, SftpConfig, AuthMethod, TransferQueue, TransferItem, ProgressListener};

#[tokio::main]
async fn main() {
    let cfg = SftpConfig { host: "127.0.0.1".into(), port: 22, username: "user".into(), auth: AuthMethod::Password { password: "password".into() }, timeout_secs: None, known_host_fingerprint: None, known_host_alg: None };
    let client = SftpClient::connect(&cfg).await.expect("connect");
    let queue = TransferQueue::start(4, client.clone());
    let progress = ProgressListener::new(|n| println!("transferred {} bytes", n));
    queue.enqueue(TransferItem { id: uuid::Uuid::nil(), local: "./local.bin".into(), remote: "/remote.bin".into(), upload: true, resume: true, progress: Some(progress.clone()) });
}
