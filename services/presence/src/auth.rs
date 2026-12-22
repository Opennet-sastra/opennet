//! Supabase access tokens, checked here without a call to Supabase per
//! request: the signature (the project's JWKS for asymmetric keys, or the
//! legacy HS256 secret), `exp`, `aud = authenticated` and the issuer.
//! `sub` is the only identity the service trusts. Tokens are never logged.

use std::time::{Duration, Instant};

use jsonwebtoken::jwk::JwkSet;
use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use serde::Deserialize;
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Debug, PartialEq, Eq)]
pub enum AuthError {
    /// No `Authorization: Bearer …` header.
    Missing,
    /// Bad signature, expired, wrong audience or issuer, unknown key.
    Invalid,
}

#[derive(Deserialize)]
struct Claims {
    sub: String,
}

/// How often an unknown `kid` may trigger a JWKS download (key rotation).
const JWKS_REFRESH_GAP: Duration = Duration::from_secs(60);

pub struct Verifier {
    issuer: String,
    jwks_url: Option<String>,
    hs256: Option<DecodingKey>,
    jwks: RwLock<(JwkSet, Option<Instant>)>,
    http: reqwest::Client,
}

impl Verifier {
    /// `supabase_url` like `https://abc.supabase.co`. `hs256_secret`: the
    /// project's legacy JWT secret, if its tokens are still signed with it.
    pub fn new(supabase_url: &str, hs256_secret: Option<&str>, use_jwks: bool) -> Self {
        let base = supabase_url.trim_end_matches('/');
        Self {
            issuer: format!("{base}/auth/v1"),
            jwks_url: use_jwks.then(|| format!("{base}/auth/v1/.well-known/jwks.json")),
            hs256: hs256_secret.map(|s| DecodingKey::from_secret(s.as_bytes())),
            jwks: RwLock::new((JwkSet { keys: Vec::new() }, None)),
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .expect("http client"),
        }
    }

    /// The user id in a valid `Authorization` header value.
    pub async fn user(&self, authorization: Option<&str>) -> Result<Uuid, AuthError> {
        let token = authorization
            .and_then(|h| h.strip_prefix("Bearer "))
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .ok_or(AuthError::Missing)?;
        let header = decode_header(token).map_err(|_| AuthError::Invalid)?;
        let key = match header.alg {
            Algorithm::HS256 => self.hs256.clone().ok_or(AuthError::Invalid)?,
            Algorithm::ES256 | Algorithm::RS256 | Algorithm::EdDSA => {
                self.jwk(header.kid.as_deref().ok_or(AuthError::Invalid)?)
                    .await?
            }
            _ => return Err(AuthError::Invalid),
        };
        let mut validation = Validation::new(header.alg);
        validation.set_audience(&["authenticated"]);
        validation.set_issuer(&[&self.issuer]);
        validation.leeway = 30;
        let data = decode::<Claims>(token, &key, &validation).map_err(|_| AuthError::Invalid)?;
        Uuid::parse_str(&data.claims.sub).map_err(|_| AuthError::Invalid)
    }

    async fn jwk(&self, kid: &str) -> Result<DecodingKey, AuthError> {
        if let Some(key) = self.cached(kid).await {
            return Ok(key);
        }
        let url = self.jwks_url.as_deref().ok_or(AuthError::Invalid)?;
        {
            let mut guard = self.jwks.write().await;
            let recent = guard.1.is_some_and(|t| t.elapsed() < JWKS_REFRESH_GAP);
            if !recent {
                guard.1 = Some(Instant::now());
                match self.download(url).await {
                    Ok(set) => guard.0 = set,
                    Err(e) => eprintln!("presence: JWKS download failed: {e}"),
                }
            }
        }
        self.cached(kid).await.ok_or(AuthError::Invalid)
    }

    async fn cached(&self, kid: &str) -> Option<DecodingKey> {
        let guard = self.jwks.read().await;
        let jwk = guard.0.find(kid)?;
        DecodingKey::from_jwk(jwk).ok()
    }

    async fn download(&self, url: &str) -> Result<JwkSet, reqwest::Error> {
        self.http
            .get(url)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }
}
