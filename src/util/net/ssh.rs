use std::{sync::Arc, time::Duration};

use russh::{
    client,
    keys::{PublicKey, PublicKeyOrCertificate},
};
use thiserror::Error;


#[derive(Debug, Error)]
pub enum SSHError {
    #[error("SSH 协议或网络错误: {0}")]
    Protocol(#[from] russh::Error),

    #[error("密钥解析失败: {0}")]
    KeyParse(#[from] russh::keys::Error),

    #[error("认证被拒绝（用户名、密码或私钥不匹配）")]
    AuthFailed,

    #[error("服务器公钥指纹不匹配")]
    HostKeyMismatch,

    #[error("连接或命令执行超时")]
    Timeout,

    #[error("未找到该服务器的公钥")]
    PubKeyNotFound,

    #[error("未支持的协议")]
    NotSupported,
}

struct Client {}

impl client::Handler for Client {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        server_public_key: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        Ok(true)
    }
}

pub struct Session {
    sesssion: client::Handle<Client>,
}


async fn exec_once(
    ip: &str,
    port: &u16,
    user: &str,
    password: &str,
) -> Result<(), russh::Error> {
    let config = Arc::new(client::Config {
        inactivity_timeout: Some(Duration::from_secs(60)),
        ..Default::default()
    });

    let mut session = client::connect(config, (ip, port), Client).await?;
    
    Ok(())
}
