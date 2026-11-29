use std::{sync::Arc, time::Duration};

use russh::{ChannelMsg, Disconnect, client, keys::PublicKeyOrCertificate};

use tokio::{io::AsyncWriteExt, net::ToSocketAddrs};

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
    ).await.unwrap();

    session.call(command).await.unwrap();
}
