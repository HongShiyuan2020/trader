use core::time;
use std::{net::IpAddr, str::FromStr, time::Duration};

use surge_ping::{Client, Config, ICMP, PingIdentifier, PingSequence};

pub struct PingParam<'a> {
    pub ip: &'a str,
    pub port: Option<&'a u16>,
}

pub struct PingRes {
    pub ip: String,
    pub port: Option<u16>,
    pub cost: i64,
    pub is_reachable: bool,
}

pub async fn ping(param: PingParam<'_>) -> PingRes {

    let (cost, is_reachable) = icmp_ping(param.ip).await;

    PingRes {
        ip: String::from(param.ip),
        port: param.port.copied(),
        cost: cost,
        is_reachable: is_reachable,
    }
}

async fn icmp_ping(ip: &str) -> (i64, bool) {
    let target: IpAddr = ip.parse().unwrap();
    
    let config = match target {
        IpAddr::V4(_) => Config::default(),
        IpAddr::V6(_) => Config::builder().kind(ICMP::V6).build(),
    };
    let client = Client::new(&config).unwrap();

    let mut pinger = client.pinger(target, PingIdentifier(80)).await;
    pinger.timeout(Duration::from_secs(3));
    
    let payload = [0u8; 56];
    let times = 4;
    let mut cost: i64 = 0;
    for seq in 0..times {
        match pinger.ping(PingSequence(seq), &payload).await {
            Ok((packet, rtt)) => {
               cost += rtt.as_millis() as i64;
            },
            Err(e) => {
                
            },
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    
    let is_reachable = cost > 0;
    cost = cost / (times as i64);

    (cost, is_reachable)
}
