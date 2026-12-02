//! Minimal Firebase Cloud Messaging HTTP v1 client. The service-account key is
//! never logged, stored in the database or sent anywhere but Google's sign-in.

use std::path::Path;
use std::time::{Duration, Instant};

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use ring::rand::SystemRandom;
use ring::signature::{RsaKeyPair, RSA_PKCS1_SHA256};
use serde::Deserialize;
use serde_json::json;

const SIGN_IN_URL: &str = "https://oauth2.googleapis.com/token";
const SCOPE: &str = "https://www.googleapis.com/auth/firebase.messaging";
const TIMEOUT: Duration = Duration::from_secs(10);
/// Access tokens last an hour; renew well before that.
const TOKEN_LIFE: Duration = Duration::from_secs(50 * 60);
/// A call older than this is not worth waking anyone for.
const PUSH_TTL: &str = "60s";

#[derive(Deserialize)]
struct ServiceAccount {
    project_id: String,
    client_email: String,
    private_key: String,
}

#[derive(Debug, PartialEq)]
pub enum Delivery {
    Sent,
    /// The app was uninstalled or its token replaced.
    Gone,
}

pub struct FcmClient {
    account: ServiceAccount,
    key: RsaKeyPair,
    http: reqwest::Client,
    access: tokio::sync::Mutex<Option<(String, Instant)>>,
}

impl FcmClient {
    /// `Ok(None)` when no key file exists: push is simply off.
    pub fn load(path: &Path) -> Result<Option<Self>, String> {
        if !path.is_file() {
            return Ok(None);
        }
        let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        let account: ServiceAccount =
            serde_json::from_str(&text).map_err(|_| "not a service-account key".to_string())?;
        let der = pem_body(&account.private_key).ok_or("the private key is not valid PEM")?;
        let key = RsaKeyPair::from_pkcs8(&der).map_err(|_| "the private key is not usable")?;
        let http = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .build()
            .map_err(|error| error.to_string())?;
        Ok(Some(Self {
            account,
            key,
            http,
            access: tokio::sync::Mutex::new(None),
        }))
    }

    /// Sends only the notification id; the phone reads the rest over the LAN.
    pub async fn wake(
        &self,
        device_token: &str,
        notification_id: i64,
    ) -> Result<Delivery, String> {
        let access = self.access_token().await?;
        let url = format!(
            "https://fcm.googleapis.com/v1/projects/{}/messages:send",
            self.account.project_id
        );
        let message = json!({ "message": {
            "token": device_token,
            "data": { "notificationId": notification_id.to_string() },
            "android": { "priority": "HIGH", "ttl": PUSH_TTL },
        }});
        let response = self
            .http
            .post(url)
            .bearer_auth(access)
            .json(&message)
            .send()
            .await
            .map_err(|error| error.without_url().to_string())?;
        match response.status().as_u16() {
            200 => Ok(Delivery::Sent),
            404 => Ok(Delivery::Gone),
            status => {
                if status == 401 {
                    *self.access.lock().await = None;
                }
                Err(format!("push refused: HTTP {status}"))
            }
        }
    }

    async fn access_token(&self) -> Result<String, String> {
        #[derive(Deserialize)]
        struct SignIn {
            access_token: String,
        }
        let mut cached = self.access.lock().await;
        if let Some((token, since)) = cached.as_ref() {
            if since.elapsed() < TOKEN_LIFE {
                return Ok(token.clone());
            }
        }
        let assertion = self.assertion(chrono::Utc::now().timestamp())?;
        let response = self
            .http
            .post(SIGN_IN_URL)
            .form(&[
                ("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer"),
                ("assertion", assertion.as_str()),
            ])
            .send()
            .await
            .map_err(|error| error.without_url().to_string())?;
        if !response.status().is_success() {
            return Err(format!("Google sign-in refused: HTTP {}", response.status()));
        }
        let body: SignIn = response
            .json()
            .await
            .map_err(|_| "unexpected sign-in answer".to_string())?;
        *cached = Some((body.access_token.clone(), Instant::now()));
        Ok(body.access_token)
    }

    fn assertion(&self, issued_at: i64) -> Result<String, String> {
        let encode = |value: serde_json::Value| URL_SAFE_NO_PAD.encode(value.to_string());
        let unsigned = format!(
            "{}.{}",
            encode(json!({ "alg": "RS256", "typ": "JWT" })),
            encode(json!({
                "iss": self.account.client_email,
                "scope": SCOPE,
                "aud": SIGN_IN_URL,
                "iat": issued_at,
                "exp": issued_at + 3600,
            }))
        );
        let mut signature = vec![0; self.key.public().modulus_len()];
        self.key
            .sign(
                &RSA_PKCS1_SHA256,
                &SystemRandom::new(),
                unsigned.as_bytes(),
                &mut signature,
            )
            .map_err(|_| "signing failed".to_string())?;
        Ok(format!("{unsigned}.{}", URL_SAFE_NO_PAD.encode(signature)))
    }
}

fn pem_body(pem: &str) -> Option<Vec<u8>> {
    let body: String = pem
        .lines()
        .filter(|line| !line.starts_with("-----"))
        .map(str::trim)
        .collect();
    STANDARD.decode(body).ok().filter(|der| !der.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_key_turns_push_off_and_a_bad_key_is_an_error() {
        let path = std::env::temp_dir().join(format!("fcm-{}.json", uuid::Uuid::new_v4()));
        assert!(matches!(FcmClient::load(&path), Ok(None)));
        std::fs::write(&path, "{\"private_key\": \"hunter2\"}").expect("write");
        let error = FcmClient::load(&path).err().expect("refused");
        assert!(!error.contains("hunter2"));
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn pem_body_strips_armour() {
        let pem = "-----BEGIN PRIVATE KEY-----\nAQID\nBAU=\n-----END PRIVATE KEY-----\n";
        assert_eq!(pem_body(pem), Some(vec![1, 2, 3, 4, 5]));
        assert_eq!(pem_body("-----BEGIN-----"), None);
    }
}
