//! Async SFTP SDK for Rust.
//!
//! Features:
//! - SFTP v3 support via russh/russh-sftp.
//! - Async API based on tokio.
//! - Upload/download with resume, directory ops, permissions, attributes.
//! - Multi-session connection management, transfer queue with progress.
//! - Cross-platform: Windows/Linux/macOS.

pub mod error;
pub mod types;
pub mod config;
pub mod session;
pub mod client;
pub mod pool;
pub mod transfer;
pub mod progress;
pub mod browser;
pub mod bookmarks;

pub use client::SftpClient;
pub use config::{SftpConfig, AuthMethod};
pub use error::{SftpError, Result};
pub use types::{FileEntry, FileAttributes};
pub use progress::{ProgressEvent, ProgressListener};
pub use transfer::{TransferQueue, TransferItem, TransferId};
pub use pool::SftpPool;
