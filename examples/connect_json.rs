use sftp_async::{SftpClient, SftpConfig, AuthMethod, TransferQueue, TransferItem, ProgressListener};
use serde::Deserialize;
use std::{env, fs};
use tokio::fs as tfs;

#[derive(Deserialize)]
struct ConnData { ip: String, port: String, user_name: String, password: String }

#[derive(Deserialize)]
struct Payload { data: ConnData }

#[tokio::main]
async fn main() {
    let cfg_json = if let Ok(v) = env::var("SFTP_CONFIG_JSON") { v } else if let Some(path) = env::args().nth(1) { fs::read_to_string(path).expect("read file") } else { panic!("set SFTP_CONFIG_JSON or pass file path") };
    let payload: Payload = serde_json::from_str(&cfg_json).expect("parse json");
    let port: u16 = payload.data.port.parse().expect("parse port");
    let cfg = SftpConfig {
        host: payload.data.ip,
        port,
        username: payload.data.user_name,
        auth: AuthMethod::Password { password: payload.data.password },
        timeout_secs: env::var("CONNECT_TIMEOUT_SECS").ok().and_then(|v| v.parse().ok()),
        known_host_fingerprint: env::var("KNOWN_HOST_FINGERPRINT").ok(),
        known_host_alg: env::var("KNOWN_HOST_ALG").ok(),
    };
    println!("准备连接: host={}, port={}, user={}", cfg.host, cfg.port, cfg.username);
    println!("认证方式: password");
    let client = SftpClient::connect(&cfg).await.expect("connect");
    println!("连接成功");
    let ver = client.protocol_version().await.expect("version");
    println!("协议版本 {}", ver);
    let action = env::var("SFTP_ACTION").unwrap_or("list".to_string());
    fn perm_sym(is_dir: bool, perm: Option<u32>) -> String {
        let p = perm.unwrap_or(0);
        let u_r = if p & 0o400 != 0 { 'r' } else { '-' };
        let u_w = if p & 0o200 != 0 { 'w' } else { '-' };
        let mut u_x = if p & 0o100 != 0 { 'x' } else { '-' };
        let g_r = if p & 0o040 != 0 { 'r' } else { '-' };
        let g_w = if p & 0o020 != 0 { 'w' } else { '-' };
        let mut g_x = if p & 0o010 != 0 { 'x' } else { '-' };
        let o_r = if p & 0o004 != 0 { 'r' } else { '-' };
        let o_w = if p & 0o002 != 0 { 'w' } else { '-' };
        let mut o_x = if p & 0o001 != 0 { 'x' } else { '-' };
        if p & 0o4000 != 0 { u_x = if u_x == 'x' { 's' } else { 'S' }; }
        if p & 0o2000 != 0 { g_x = if g_x == 'x' { 's' } else { 'S' }; }
        if p & 0o1000 != 0 { o_x = if o_x == 'x' { 't' } else { 'T' }; }
        let ty = if is_dir { 'd' } else { '-' };
        format!("{}{}{}{}{}{}{}{}{}{}", ty, u_r, u_w, u_x, g_r, g_w, g_x, o_r, o_w, o_x)
    }
    match action.as_str() {
        "list" => {
            let list_path = env::var("LIST_PATH").unwrap_or("/".to_string());
            println!("尝试读取属性: {}", list_path);
            match client.stat(&list_path).await {
                Ok(attrs) => {
                    let perm_oct = attrs.perm.map(|p| format!("{:o}", p));
                    let perm_sym = perm_sym(attrs.is_dir, attrs.perm);
                    println!(
                        "size={} is_dir={} uid={:?} gid={:?} perm_oct={:?} perm_sym={} mtime={:?} atime={:?}",
                        attrs.size,
                        attrs.is_dir,
                        attrs.uid,
                        attrs.gid,
                        perm_oct,
                        perm_sym,
                        attrs.mtime.map(|t| t.to_rfc3339()),
                        attrs.atime.map(|t| t.to_rfc3339())
                    );
                }
                Err(e) => {
                    println!("stat {} 失败: {:?}", list_path, e);
                }
            }
            println!("尝试列目录: {}", list_path);
            match client.readdir(&list_path).await {
                Ok(entries) => {
                    println!("{} 列出 {} 项", list_path, entries.len());
                    for e in entries.into_iter().take(50) {
                        let perm_oct = e.attrs.perm.map(|p| format!("{:o}", p));
                        let perm_sym = perm_sym(e.attrs.is_dir, e.attrs.perm);
                        println!(
                            "{}\t{}\tsize={} perm_oct={:?} perm_sym={} uid={:?} gid={:?} mtime={:?} atime={:?}",
                            if e.attrs.is_dir { "[D]" } else { "[F]" },
                            e.name,
                            e.attrs.size,
                            perm_oct,
                            perm_sym,
                            e.attrs.uid,
                            e.attrs.gid,
                            e.attrs.mtime.map(|t| t.to_rfc3339()),
                            e.attrs.atime.map(|t| t.to_rfc3339())
                        );
                    }
                }
                Err(e) => {
                    println!("readdir {} 失败: {:?}", list_path, e);
                }
            }
        }
        "stat" => {
            let path = env::var("STAT_PATH").unwrap_or("/".to_string());
            match client.stat(&path).await {
                Ok(attrs) => {
                    let perm_oct = attrs.perm.map(|p| format!("{:o}", p));
                    let perm_sym = perm_sym(attrs.is_dir, attrs.perm);
                    println!(
                        "size={} is_dir={} uid={:?} gid={:?} perm_oct={:?} perm_sym={} mtime={:?} atime={:?}",
                        attrs.size, attrs.is_dir, attrs.uid, attrs.gid, perm_oct, perm_sym,
                        attrs.mtime.map(|t| t.to_rfc3339()), attrs.atime.map(|t| t.to_rfc3339())
                    );
                },
                Err(e) => println!("stat 失败: {:?}", e),
            }
        }
        "upload" => {
            let local = env::var("UPLOAD_LOCAL").expect("UPLOAD_LOCAL");
            let remote = env::var("UPLOAD_REMOTE").expect("UPLOAD_REMOTE");
            let resume = env::var("RESUME").ok().map(|v| v == "true" || v == "1").unwrap_or(true);
            let progress = ProgressListener::new(|n| println!("上传进度: {} bytes", n));
            match client.upload(&local, &remote, resume, Some(progress)).await {
                Ok(_) => println!("上传完成: {} -> {}", local, remote),
                Err(e) => println!("上传失败: {:?}", e),
            }
            if env::var("VERIFY_UPLOAD").ok().map(|v| v == "true" || v == "1").unwrap_or(false) {
                let lh = client.sha256_local(&local).await.ok();
                let rh = client.sha256_remote(&remote).await.ok();
                println!("上传校验: local_hash={:?} remote_hash={:?} equal={}", lh, rh, lh.is_some() && rh.is_some() && lh == rh);
            }
        }
        "exists" => {
            let path = env::var("EXISTS_PATH").expect("EXISTS_PATH");
            match client.exists(&path).await { Ok(b) => println!("存在性: {} -> {}", path, b), Err(e) => println!("exists 失败: {:?}", e) }
        }
        "rename" => {
            let old = env::var("RENAME_OLD").expect("RENAME_OLD");
            let new = env::var("RENAME_NEW").expect("RENAME_NEW");
            match client.rename(&old, &new).await { Ok(_) => println!("已重命名: {} -> {}", old, new), Err(e) => println!("重命名失败: {:?}", e) }
        }
        "remove_file" => {
            let path = env::var("REMOVE_PATH").expect("REMOVE_PATH");
            match client.remove_file(&path).await { Ok(_) => println!("已删除文件: {}", path), Err(e) => println!("删除文件失败: {:?}", e) }
        }
        "download" => {
            let remote = env::var("DOWNLOAD_REMOTE").expect("DOWNLOAD_REMOTE");
            let local = env::var("DOWNLOAD_LOCAL").expect("DOWNLOAD_LOCAL");
            let resume = env::var("RESUME").ok().map(|v| v == "true" || v == "1").unwrap_or(true);
            let progress = ProgressListener::new(|n| println!("下载进度: {} bytes", n));
            match client.download(&remote, &local, resume, Some(progress)).await {
                Ok(_) => println!("下载完成: {} -> {}", remote, local),
                Err(e) => println!("下载失败: {:?}", e),
            }
        }
        "hash_remote" => {
            let remote = env::var("HASH_REMOTE_PATH").expect("HASH_REMOTE_PATH");
            match client.sha256_remote(&remote).await { Ok(h) => println!("远端SHA256: {} -> {}", remote, h), Err(e) => println!("计算远端SHA256失败: {:?}", e) }
        }
        "hash_local" => {
            let local = env::var("HASH_LOCAL_PATH").expect("HASH_LOCAL_PATH");
            match client.sha256_local(&local).await { Ok(h) => println!("本地SHA256: {} -> {}", local, h), Err(e) => println!("计算本地SHA256失败: {:?}", e) }
        }
        "verify_remote" => {
            let remote = env::var("VERIFY_REMOTE_PATH").expect("VERIFY_REMOTE_PATH");
            let expected = env::var("VERIFY_EXPECTED").expect("VERIFY_EXPECTED");
            match client.verify_sha256_remote(&remote, &expected).await { Ok(ok) => println!("校验远端SHA256: {} -> {}", remote, ok), Err(e) => println!("校验失败: {:?}", e) }
        }
        "mkdir" => {
            let path = env::var("MKDIR_PATH").expect("MKDIR_PATH");
            let mode = env::var("MKDIR_MODE").ok().and_then(|v| u32::from_str_radix(&v, 8).ok()).unwrap_or(0o755) as i32;
            match client.mkdir(&path, mode).await { Ok(_) => println!("已创建目录: {} mode={:o} (八进制)", path, mode), Err(e) => println!("创建目录失败: {:?}", e) }
        }
        "chmod" => {
            let path = env::var("CHMOD_PATH").expect("CHMOD_PATH");
            let mode = env::var("CHMOD_MODE").ok().and_then(|v| u32::from_str_radix(&v, 8).ok()).unwrap_or(0o755);
            match client.chmod(&path, mode).await { Ok(_) => println!("已修改权限: {} mode={:o} (八进制)", path, mode), Err(e) => println!("修改权限失败: {:?}", e) }
        }
        "chown" => {
            let path = env::var("CHOWN_PATH").expect("CHOWN_PATH");
            let uid: u32 = env::var("CHOWN_UID").expect("CHOWN_UID").parse().expect("uid");
            let gid: u32 = env::var("CHOWN_GID").expect("CHOWN_GID").parse().expect("gid");
            match client.chown(&path, uid, gid).await { Ok(_) => println!("已修改属主: {} uid={} gid={}", path, uid, gid), Err(e) => println!("修改属主失败: {:?}", e) }
        }
        "list_recursive" => {
            let base = env::var("LIST_PATH").unwrap_or("/".to_string());
            let max_depth: usize = env::var("LIST_MAX_DEPTH").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
            let min_size: Option<u64> = env::var("LIST_MIN_SIZE").ok().and_then(|v| v.parse().ok());
            let filter_ext = env::var("LIST_FILTER_EXT").ok();
            let mut stack = Vec::new();
            stack.push((base, 0usize));
            while let Some((path, depth)) = stack.pop() {
                match client.readdir(&path).await {
                    Ok(mut entries) => {
                        entries.sort_by(|a,b| a.name.cmp(&b.name));
                        for e in entries {
                            let perm_oct = e.attrs.perm.map(|p| format!("{:o}", p));
                            let perm_sym = perm_sym(e.attrs.is_dir, e.attrs.perm);
                            let pass_size = min_size.map(|m| e.attrs.size >= m).unwrap_or(true);
                            let pass_ext = if let Some(ext) = &filter_ext { if !e.attrs.is_dir { e.name.ends_with(ext) } else { true } } else { true };
                            if pass_size && pass_ext {
                                println!(
                                    "{}\t{}\t{}\tsize={} perm_oct={:?} perm_sym={} uid={:?} gid={:?} mtime={:?}",
                                    if e.attrs.is_dir { "[D]" } else { "[F]" },
                                    path,
                                    e.name,
                                    e.attrs.size,
                                    perm_oct,
                                    perm_sym,
                                    e.attrs.uid,
                                    e.attrs.gid,
                                    e.attrs.mtime.map(|t| t.to_rfc3339())
                                );
                            }
                            if e.attrs.is_dir && depth < max_depth {
                                let next = format!("{}/{}", path, e.name);
                                stack.push((next, depth+1));
                            }
                        }
                    }
                    Err(_) => println!("读取目录失败: {}", path),
                }
            }
        }
        "sync_upload" => {
            let local_root = env::var("SYNC_LOCAL_DIR").expect("SYNC_LOCAL_DIR");
            let remote_root = env::var("SYNC_REMOTE_DIR").expect("SYNC_REMOTE_DIR");
            let resume = env::var("SYNC_RESUME").ok().map(|v| v == "true" || v == "1").unwrap_or(true);
            let concurrency: usize = env::var("SYNC_CONCURRENCY").ok().and_then(|v| v.parse().ok()).unwrap_or(4);
            let verify = env::var("SYNC_VERIFY").ok().map(|v| v == "true" || v == "1").unwrap_or(false);
            let queue = TransferQueue::start(concurrency, client.clone());
            let progress = ProgressListener::new(|n| println!("队列上传进度: {} bytes", n));
            let mut stack = vec![std::path::PathBuf::from(&local_root)];
            while let Some(p) = stack.pop() {
                let mut rd = match tfs::read_dir(&p).await { Ok(r) => r, Err(_) => continue };
                while let Ok(Some(e)) = rd.next_entry().await {
                    let path = e.path();
                    let meta = match e.metadata().await { Ok(m) => m, Err(_) => continue };
                    let rel = path.strip_prefix(&local_root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
                    let remote = format!("{}/{}", remote_root.trim_end_matches('/'), rel.trim_start_matches('/'));
                    if meta.is_dir() {
                        let _ = client.mkdir(&remote, 0o755).await;
                        stack.push(path);
                    } else {
                        queue.enqueue(TransferItem { id: uuid::Uuid::nil(), local: path.to_string_lossy().to_string(), remote: remote.clone(), upload: true, resume, progress: Some(progress.clone()) });
                        if verify {
                            let lh = client.sha256_local(&path.to_string_lossy()).await.ok();
                            let rh = client.sha256_remote(&remote).await.ok();
                            println!("同步校验: {} -> {:?} == {:?}", remote, lh, rh);
                        }
                    }
                }
            }
            println!("同步上传已入队");
            tokio::time::sleep(std::time::Duration::from_secs(3)).await;
        }
        "queue_uploads" => {
            let items = env::var("QUEUE_UPLOADS").expect("QUEUE_UPLOADS");
            let concurrency: usize = env::var("QUEUE_CONCURRENCY").ok().and_then(|v| v.parse().ok()).unwrap_or(4);
            let resume = env::var("QUEUE_RESUME").ok().map(|v| v == "true" || v == "1").unwrap_or(true);
            let queue = TransferQueue::start(concurrency, client.clone());
            let progress = ProgressListener::new(|n| println!("队列上传进度: {} bytes", n));
            for pair in items.split(';') {
                let mut parts = pair.split(',');
                let local = parts.next().unwrap_or("").to_string();
                let remote = parts.next().unwrap_or("").to_string();
                if local.is_empty() || remote.is_empty() { continue; }
                queue.enqueue(TransferItem { id: uuid::Uuid::nil(), local, remote, upload: true, resume, progress: Some(progress.clone()) });
            }
            println!("已入队上传任务");
            tokio::time::sleep(std::time::Duration::from_secs(3)).await;
        }
        _ => {
            println!("未知动作: {}", action);
        }
    }
}

