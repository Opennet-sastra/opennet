//! HTTP API. Every route but `/healthz` needs a Supabase access token.
//! See docs/presence-service.md for the contract.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, put};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::auth::{AuthError, Verifier};
use crate::limit::{Kind, Limiter};
use crate::spot;
use crate::store::Store;

pub const MAX_VIEWERS: usize = 500;
const MAX_BODY: usize = 32 * 1024;

pub struct App {
    pub store: Store,
    pub verifier: Verifier,
    pub limiter: Limiter,
}

pub fn router(app: Arc<App>) -> Router {
    Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .route("/v1/me/spot", put(put_spot))
        .route("/v1/me/viewers", put(put_viewers))
        .route("/v1/me", axum::routing::delete(delete_me))
        .route("/v1/friends", get(get_friends))
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .with_state(app)
}

pub enum ApiError {
    Unauthorized,
    TooMany,
    Bad(&'static str),
    Store,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, msg) = match self {
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "sign in again"),
            Self::TooMany => (StatusCode::TOO_MANY_REQUESTS, "slow down"),
            Self::Bad(m) => (StatusCode::BAD_REQUEST, m),
            Self::Store => (StatusCode::SERVICE_UNAVAILABLE, "try again later"),
        };
        (status, Json(json!({ "error": msg }))).into_response()
    }
}

impl From<mongodb::error::Error> for ApiError {
    fn from(e: mongodb::error::Error) -> Self {
        eprintln!("presence: store error: {e}");
        Self::Store
    }
}

async fn caller(app: &App, headers: &HeaderMap, kind: Kind) -> Result<Uuid, ApiError> {
    let auth = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok());
    let user = app.verifier.user(auth).await.map_err(|e| match e {
        AuthError::Missing | AuthError::Invalid => ApiError::Unauthorized,
    })?;
    if app.limiter.allow(user, kind) {
        Ok(user)
    } else {
        Err(ApiError::TooMany)
    }
}

/// `{"s": <packed spot>}` or `{"s": null}` (ghost). See `spot.rs`.
async fn put_spot(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
    body: Result<Json<serde_json::Value>, axum::extract::rejection::JsonRejection>,
) -> Result<StatusCode, ApiError> {
    const SHAPE: &str = "expected {\"s\": packed spot or null}";
    let me = caller(&app, &headers, Kind::Write).await?;
    let Json(body) = body.map_err(|_| ApiError::Bad(SHAPE))?;
    // `s` must be present: a missing field must not read as "ghost".
    let spot = match body.get("s") {
        Some(serde_json::Value::Null) => None,
        Some(serde_json::Value::Number(n)) => {
            let s = n
                .as_i64()
                .and_then(|v| i32::try_from(v).ok())
                .filter(|&v| spot::valid(v))
                .ok_or(ApiError::Bad("s is not a valid packed grid spot"))?;
            Some(s)
        }
        _ => return Err(ApiError::Bad(SHAPE)),
    };
    app.store.set_spot(me, spot).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct ViewersBody {
    v: Vec<String>,
}

async fn put_viewers(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
    body: Result<Json<ViewersBody>, axum::extract::rejection::JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let me = caller(&app, &headers, Kind::Write).await?;
    let Json(body) = body.map_err(|_| ApiError::Bad("expected {\"v\": [uuid, ...]}"))?;
    if body.v.len() > MAX_VIEWERS {
        return Err(ApiError::Bad("at most 500 viewers"));
    }
    let mut ids = Vec::with_capacity(body.v.len());
    for v in &body.v {
        let id = Uuid::parse_str(v).map_err(|_| ApiError::Bad("viewers must be user ids"))?;
        if id != me && !ids.contains(&id) {
            ids.push(id);
        }
    }
    app.store.set_viewers(me, &ids).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_friends(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let me = caller(&app, &headers, Kind::Read).await?;
    let friends = app.store.friends(me).await?;
    let mut h = DefaultHasher::new();
    friends.hash(&mut h);
    let etag = format!("\"{:016x}\"", h.finish());
    let unchanged = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v == etag);
    if unchanged {
        return Ok((StatusCode::NOT_MODIFIED, [(header::ETAG, etag)]).into_response());
    }
    Ok((
        [
            (header::ETAG, etag),
            (header::CACHE_CONTROL, "private, no-cache".to_owned()),
        ],
        Json(friends),
    )
        .into_response())
}

async fn delete_me(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    let me = caller(&app, &headers, Kind::Write).await?;
    app.store.delete(me).await?;
    Ok(StatusCode::NO_CONTENT)
}
