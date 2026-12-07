use chrono::Utc;
use rand::RngExt;

const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ\
                             abcdefghijklmnopqrstuvwxyz\
                             0123456789_";


pub async fn rand_str(len: u32) -> String {
    let mut rng = rand::rng();
    (0..len)
        .map(|_| {
            CHARSET[rng.random_range(0..CHARSET.len())] as char
        })
    .collect::<String>()
}

pub async fn rand_str_with_time(len: u32) -> String {
    format!("{}.{}", Utc::now().timestamp_millis(), rand_str(len).await)
}
