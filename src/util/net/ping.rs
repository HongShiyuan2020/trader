use std::{net::IpAddr, time::Duration};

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

    let (cost, is_reachable) = icmp_ping(param.ip, 1).await;

    PingRes {
        ip: String::from(param.ip),
        port: param.port.copied(),
        cost: cost,
        is_reachable: is_reachable,
    }
}

async fn icmp_ping(ip: &str, times: i32) -> (i64, bool) {
    let target: IpAddr = ip.parse().unwrap();
    
    let config = match target {
        IpAddr::V4(_) => Config::default(),
        IpAddr::V6(_) => Config::builder().kind(ICMP::V6).build(),
    };
    let client = Client::new(&config).unwrap();

    let mut pinger = client.pinger(target, PingIdentifier(80)).await;
    pinger.timeout(Duration::from_secs(3));
    
    let payload = [0u8; 56];
    let mut cost: i64 = 0;
    for seq in 0..times {
        match pinger.ping(PingSequence(seq as u16), &payload).await {
            Ok((_, rtt)) => {
               cost += rtt.as_millis() as i64;
            },
            Err(_) => {
                
            },
        }
        if times == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    
    let is_reachable = cost > 0;
    cost = cost / (times as i64);

    (cost, is_reachable)
}
