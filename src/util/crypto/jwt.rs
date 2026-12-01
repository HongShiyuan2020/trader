use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::Sha256;
use thiserror::Error;

#[derive(Debug, Serialize, Deserialize)]
pub struct JWTHeader {
    alg: String,
    typ: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JWTData<T: Serialize> {
    pub header: JWTHeader,
    pub payload: T,
    pub sign: String,
}

impl<T: Serialize> JWTData<T> {
    pub fn to_string(&self) -> String {
        todo!()
    }

    pub fn try_from_string(s: String) -> Self {
        todo!()
    }
}

pub struct JWTClient {
    secert: Vec<u8>,
}

#[derive(Debug, Error)]
pub enum JWTError {
    #[error("JWT Error!")]
    Unknown,
}

impl JWTClient {
    pub fn new(secert: Vec<u8>) -> Self {
        JWTClient {
            secert: secert
        }
    }

    pub async fn encode<T: Serialize>(&self, payload: &T) -> Result<String, JWTError> {
        let header = JWTHeader {
            alg: "HS256".to_string(),
            typ: "JWT".to_string(),
        };

        let header_b64 =
            URL_SAFE_NO_PAD.encode(serde_json::to_vec(&header).map_err(|_| JWTError::Unknown)?);
        let payload_b64 =
            URL_SAFE_NO_PAD.encode(serde_json::to_vec(payload).map_err(|_| JWTError::Unknown)?);

        let mut mac = Hmac::<Sha256>::new_from_slice(&self.secert).map_err(|_| JWTError::Unknown)?;
        mac.update(format!("{header_b64}.{payload_b64}").as_bytes());

        let sign = mac.finalize().into_bytes();
        let sign_b64 = URL_SAFE_NO_PAD.encode(sign);

        Ok(format!("{header_b64}.{payload_b64}.{sign_b64}"))
    }

    pub async fn decode<T>(&self, token: String) -> Result<T, JWTError>
    where
        T: DeserializeOwned,
    {
        let mut parts = token.split('.');
        let (Some(header_b64), Some(payload_64), Some(sign_64), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(JWTError::Unknown);
        };

        let mut mac = Hmac::<Sha256>::new_from_slice(&self.secert).map_err(|_| JWTError::Unknown)?;
        mac.update(format!("{header_b64}.{payload_64}").as_bytes());
        mac.verify_slice(
            &URL_SAFE_NO_PAD
                .decode(sign_64)
                .map_err(|_| JWTError::Unknown)?,
        )
        .map_err(|_| JWTError::Unknown)?;

        serde_json::from_slice(
            &URL_SAFE_NO_PAD
                .decode(payload_64)
                .map_err(|_| JWTError::Unknown)?,
        )
        .map_err(|_| JWTError::Unknown)
    }
}
