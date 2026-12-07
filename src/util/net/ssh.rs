use std::{sync::Arc, time::Duration};

use hmac::digest::const_oid;
use russh::{
    ChannelMsg::{self},
    Disconnect, Error, client,
    keys::{
        PrivateKey, PrivateKeyWithHashAlg, PublicKeyOrCertificate, decode_secret_key,
        ssh_key::authorized_keys,
    },
};

pub fn shell_escape(s: &str) -> String {
    let mut escaped = String::with_capacity(s.len() + 2);
    escaped.push('\'');
    for ch in s.chars() {
        if ch == '\'' {
            escaped.push_str("'\\''");
        } else {
            escaped.push(ch);
        }
    }
    escaped.push('\'');
    escaped
}

use tokio::{io::AsyncWriteExt, net::ToSocketAddrs};
use tracing::debug;

use crate::error::app_error::AppError;

struct SSHClient {}

impl client::Handler for SSHClient {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        server_public_key: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        Ok(true)
    }
}

pub struct SSHSession {
    session: client::Handle<SSHClient>,
}

impl SSHSession {
    pub async fn connect<A: ToSocketAddrs>(
        addrs: A,
        user: String,
        password: String,
    ) -> Result<Self, russh::Error> {
        let ccf = client::Config {
            inactivity_timeout: Some(Duration::from_secs(5)),
            ..<_>::default()
        };

        let config = Arc::new(ccf);
        let client = SSHClient {};

        let mut session = client::connect(config, addrs, client).await?;
        session.authenticate_password(user, password).await?;

        Ok(Self { session })
    }

    pub async fn connect_with_key<A: ToSocketAddrs>(
        addrs: A,
        user: &str,
        pri_key: &str,
    ) -> Result<Self, russh::Error> {
        let ccf = client::Config {
            inactivity_timeout: Some(Duration::from_secs(60*60)),
            ..<_>::default()
        };

        let config = Arc::new(ccf);
        let client = SSHClient {};

        let mut session = client::connect(config, addrs, client).await?;
        let auth_res = session
            .authenticate_publickey(
                user,
                PrivateKeyWithHashAlg::new(
                    Arc::new(
                        decode_secret_key(pri_key, None)
                            .map_err(|_| russh::Error::CouldNotReadKey)?,
                    ),
                    None,
                ),
            )
            .await?;

        if !auth_res.success() {
            return Err(russh::Error::NotAuthenticated);
        }

        Ok(Self { session: session })
    }

    pub async fn call(&mut self, command: &str) -> Result<u32, russh::Error> {
        let mut channel = self.session.channel_open_session().await?;
        channel.exec(true, command).await?;

        let mut code = None;
        let mut stdout = tokio::io::stdout();

        loop {
            let Some(msg) = channel.wait().await else {
                break;
            };

            match msg {
                ChannelMsg::Data { ref data } => {
                    stdout.write_all(data).await?;
                    stdout.flush().await?;
                }
                ChannelMsg::ExitStatus { exit_status } => {
                    code = Some(exit_status);
                }
                _ => {}
            }
        }
        Ok(code.expect("Err!"))
    }

    pub async fn close(&mut self) -> Result<(), russh::Error> {
        self.session
            .disconnect(Disconnect::ByApplication, "", "English")
            .await?;
        Ok(())
    }

    pub async fn run_script(
        &mut self,
        script: &str,
        envs: Option<Vec<(&str, &str)>>
    ) -> Result<(String, String, Option<u32>), russh::Error> {
        let mut channel = self.session.channel_open_session().await?;
        
        let mut payload = String::new();
        if let Some(e) = envs {
            e.iter().for_each(|v| {
                payload.push_str(format!("export {}={}\n", v.0, shell_escape(v.1)).as_str());
            });
        }
        
        payload.push_str(script);
        
        channel.exec(true, "bash -se").await?;
        channel.data(payload.as_bytes()).await?;
        channel.eof().await?;

        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let mut exit_code = None;

        while let Some(msg) = channel.wait().await {
            match msg {
                ChannelMsg::Data { data } => {
                    stdout.extend_from_slice(&data);
                }
                ChannelMsg::ExtendedData { data, ext: 1 } => {
                    stderr.extend_from_slice(&data);
                }
                ChannelMsg::ExitStatus { exit_status } => {
                    exit_code = Some(exit_status);
                }
                ChannelMsg::Close {} => break,
                _ => {}
            }
        }

        Ok((
            String::from_utf8_lossy(&stdout).into_owned(),
            String::from_utf8_lossy(&stderr).into_owned(),
            exit_code,
        ))
    }
}

pub async fn exec_once<A: ToSocketAddrs>(
    addr: A,
    user: impl Into<String>,
    password: impl Into<String>,
    command: &str,
) {
    let mut session = SSHSession::connect(
        addr,
        user.try_into().expect(""),
        password.try_into().expect(""),
    )
    .await
    .unwrap();

    session.call(command).await.unwrap();
}

pub async fn exec_once_with_key<A: ToSocketAddrs>(
    addr: A,
    user: &str,
    pri_key: &str,
    command: &str,
) -> Result<(), AppError> {
    let mut session = SSHSession::connect_with_key(addr, user, pri_key).await?;
    debug!("Here finished session ceate.");
    let code = session.call(command).await?;
    debug!("{code}");
    session.close().await?;
    Ok(())
}

pub async fn run_script_with_key<A: ToSocketAddrs>(
    addr: A,
    user: &str,
    pri_key: &str,
    script: &str,
    envs: Option<Vec<(&str, &str)>>
) -> Result<(String, String, Option<u32>), AppError> {
    let mut session = SSHSession::connect_with_key(addr, user, pri_key).await?;
    let res = session.run_script(script, envs).await?;
    session.close().await?;
    Ok(res)
}

pub async fn generate_ssh_key(comment: &str) -> Result<(String, String), russh::Error> {
    let mut pri_key = PrivateKey::random(&mut rand::rng(), russh::keys::Algorithm::Ed25519)?;

    pri_key.set_comment(comment);
    let pri_pem = pri_key.to_openssh(russh::keys::ssh_key::LineEnding::LF)?;
    let pub_openssh = pri_key.public_key().to_openssh()?;

    Ok((pri_pem.to_string(), pub_openssh.to_string()))
}
