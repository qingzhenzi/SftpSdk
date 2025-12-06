SFTP Async SDK for Rust

项目概述
- 基于 `russh / russh-sftp` 的异步 SFTP SDK，运行在 `tokio`。
- 支持 SFTP v3，文件/目录操作、上传/下载（支持断点续传）、属性/权限、并发队列与进度回调。
- 支持主机指纹校验与连接超时。

快速开始
- 构建：`cargo build`
- 运行示例：
  - 使用环境变量传入配置：
    - `SFTP_CONFIG_JSON` 示例：`{"code":200,"data":{"ip":"<host>","port":"<port>","user_name":"<user>","password":"<pass>"}}`
    - 运行：`cargo run --example connect_json`
  - 或传入 JSON 文件路径：`cargo run --example connect_json -- d:\path\to\config.json`
- 常用环境变量：
  - `SFTP_ACTION`：选择示例动作，默认 `list`
  - `CONNECT_TIMEOUT_SECS`：连接超时秒数，例如 `10`
  - `KNOWN_HOST_FINGERPRINT`：主机指纹（例如 `SHA256:xxxx...`），未设置时接受服务器密钥
  - `KNOWN_HOST_ALG`：指纹算法（`SHA256`/`SHA512`）

示例动作
- 列目录与属性：
  - `SFTP_ACTION=list`，`LIST_PATH=/`
  - 递归：`SFTP_ACTION=list_recursive`，可选 `LIST_MAX_DEPTH`、`LIST_MIN_SIZE`、`LIST_FILTER_EXT`
- stat：`SFTP_ACTION=stat`，`STAT_PATH=/path`
- 上传：`SFTP_ACTION=upload`，`UPLOAD_LOCAL`、`UPLOAD_REMOTE`，可选 `RESUME=1`、`VERIFY_UPLOAD=1`
- 下载：`SFTP_ACTION=download`，`DOWNLOAD_REMOTE`、`DOWNLOAD_LOCAL`，可选 `RESUME=1`
- 队列并发上传：`SFTP_ACTION=queue_uploads`，`QUEUE_UPLOADS="localA,remoteA;localB,remoteB"`，`QUEUE_CONCURRENCY=4`
- 目录同步上传：`SFTP_ACTION=sync_upload`，`SYNC_LOCAL_DIR`、`SYNC_REMOTE_DIR`，可选 `SYNC_CONCURRENCY`、`SYNC_RESUME`、`SYNC_VERIFY`
- 目录/权限/属主：
  - 创建目录：`SFTP_ACTION=mkdir`，`MKDIR_PATH`，`MKDIR_MODE=755`
  - 修改权限：`SFTP_ACTION=chmod`，`CHMOD_PATH`，`CHMOD_MODE=644`
  - 修改属主：`SFTP_ACTION=chown`，`CHOWN_PATH`，`CHOWN_UID=1000`，`CHOWN_GID=1000`
- 其他：
  - `exists`：`EXISTS_PATH`
  - `rename`：`RENAME_OLD`、`RENAME_NEW`
  - `remove_file`：`REMOVE_PATH`
  - `hash_remote`：`HASH_REMOTE_PATH`
  - `hash_local`：`HASH_LOCAL_PATH`
  - `verify_remote`：`VERIFY_REMOTE_PATH`、`VERIFY_EXPECTED`

配置说明
- 结构体 `SftpConfig`：
  - `host`、`port`、`username`
  - `auth`：`Password { password }` 或 `KeyFile { private_key, passphrase }`
  - `timeout_secs`：连接整体超时
  - `known_host_fingerprint`：主机指纹字符串
  - `known_host_alg`：指纹算法（如 `SHA256`）

测试
- 集成测试需设置环境变量：`SFTP_TEST_HOST`、`SFTP_TEST_USER`、`SFTP_TEST_PASS`、可选 `SFTP_TEST_PORT`、`SFTP_TEST_FP`、`SFTP_TEST_FP_ALG`
- 运行：`cargo test --test integration`

许可证
- Apache-2.0

