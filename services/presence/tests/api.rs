//! End-to-end tests of the HTTP API against a real MongoDB.
//! Set `PRESENCE_TEST_MONGO` (e.g. `mongodb://127.0.0.1:27017`) to run them;
//! without it they pass without doing anything.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use jsonwebtoken::{encode, EncodingKey, Header};
use opennet_presence::api::{router, App};
use opennet_presence::auth::Verifier;
use opennet_presence::limit::Limiter;
use opennet_presence::store::Store;
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

const URL: &str = "https://test.supabase.co";
const SECRET: &str = "test-secret-at-least-32-bytes-long!!";

async fn app() -> Option<Router> {
    let uri = std::env::var("PRESENCE_TEST_MONGO").ok()?;
    let db = format!("presence_test_{}", Uuid::new_v4().simple());
    let store = Store::connect(&uri, &db).await.expect("mongo");
    Some(router(Arc::new(App {
        store,
        verifier: Verifier::new(URL, Some(SECRET), false),
        limiter: Limiter::default(),
    })))
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

fn token_with(sub: &str, aud: &str, iss: &str, exp: u64, secret: &str) -> String {
    encode(
        &Header::default(),
        &json!({ "sub": sub, "aud": aud, "iss": iss, "exp": exp, "role": "authenticated" }),
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .unwrap()
}

fn token(user: Uuid) -> String {
    token_with(
        &user.to_string(),
        "authenticated",
        &format!("{URL}/auth/v1"),
        now() + 3600,
        SECRET,
    )
}

async fn call(
    app: &Router,
    method: &str,
    path: &str,
    auth: Option<&str>,
    body: Option<Value>,
    etag: Option<&str>,
) -> (StatusCode, Option<String>, Value) {
    let mut req = Request::builder().method(method).uri(path);
    if let Some(t) = auth {
        req = req.header("authorization", format!("Bearer {t}"));
    }
    if let Some(e) = etag {
        req = req.header("if-none-match", e);
    }
    let req = match body {
        Some(b) => req
            .header("content-type", "application/json")
            .body(Body::from(b.to_string())),
        None => req.body(Body::empty()),
    }
    .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let tag = res
        .headers()
        .get("etag")
        .map(|v| v.to_str().unwrap().to_owned());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, tag, json)
}

#[tokio::test]
async fn only_listed_viewers_see_a_spot() {
    let Some(app) = app().await else { return };
    let (a, b, c) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let (ta, tb, tc) = (token(a), token(b), token(c));

    // A shares with B only.
    let r = call(
        &app,
        "PUT",
        "/v1/me/viewers",
        Some(&ta),
        Some(json!({"v": [b.to_string()]})),
        None,
    )
    .await;
    assert_eq!(r.0, StatusCode::NO_CONTENT);
    let r = call(
        &app,
        "PUT",
        "/v1/me/spot",
        Some(&ta),
        Some(json!({"s": 2_687_255})),
        None,
    )
    .await;
    assert_eq!(r.0, StatusCode::NO_CONTENT);

    let (s, _, body) = call(&app, "GET", "/v1/friends", Some(&tb), None, None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(body[0]["i"], a.to_string());
    assert_eq!(body[0]["s"], 2_687_255);

    // C is not a viewer: sees nothing.
    let (_, _, body) = call(&app, "GET", "/v1/friends", Some(&tc), None, None).await;
    assert_eq!(body, json!([]));

    // A removes B: B no longer sees A.
    call(
        &app,
        "PUT",
        "/v1/me/viewers",
        Some(&ta),
        Some(json!({"v": []})),
        None,
    )
    .await;
    let (_, _, body) = call(&app, "GET", "/v1/friends", Some(&tb), None, None).await;
    assert_eq!(body, json!([]));
}

#[tokio::test]
async fn ghost_unchanged_and_delete() {
    let Some(app) = app().await else { return };
    let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
    let (ta, tb) = (token(a), token(b));
    call(
        &app,
        "PUT",
        "/v1/me/viewers",
        Some(&ta),
        Some(json!({"v": [b.to_string()]})),
        None,
    )
    .await;
    call(
        &app,
        "PUT",
        "/v1/me/spot",
        Some(&ta),
        Some(json!({"s": 1_000})),
        None,
    )
    .await;

    let (_, tag, _) = call(&app, "GET", "/v1/friends", Some(&tb), None, None).await;
    let tag = tag.expect("etag");
    let (s, _, _) = call(&app, "GET", "/v1/friends", Some(&tb), None, Some(&tag)).await;
    assert_eq!(s, StatusCode::NOT_MODIFIED);

    // Ghost: the spot disappears, the friend shows as ghost, the ETag changes.
    call(
        &app,
        "PUT",
        "/v1/me/spot",
        Some(&ta),
        Some(json!({"s": null})),
        None,
    )
    .await;
    let (s, _, body) = call(&app, "GET", "/v1/friends", Some(&tb), None, Some(&tag)).await;
    assert_eq!(s, StatusCode::OK);
    // Ghost: no `s` at all.
    assert!(body[0].get("s").is_none());
    assert!(body[0]["t"].is_i64());

    let (s, _, _) = call(&app, "DELETE", "/v1/me", Some(&ta), None, None).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (_, _, body) = call(&app, "GET", "/v1/friends", Some(&tb), None, None).await;
    assert_eq!(body, json!([]));
}

#[tokio::test]
async fn bad_tokens_are_refused() {
    let Some(app) = app().await else { return };
    let user = Uuid::new_v4().to_string();
    let iss = format!("{URL}/auth/v1");
    let cases = [
        None,
        Some("not-a-jwt".to_owned()),
        Some(token_with(
            &user,
            "authenticated",
            &iss,
            now() - 3600,
            SECRET,
        )), // expired
        Some(token_with(&user, "anon", &iss, now() + 3600, SECRET)), // wrong audience
        Some(token_with(
            &user,
            "authenticated",
            "https://evil.example/auth/v1",
            now() + 3600,
            SECRET,
        )),
        Some(token_with(
            &user,
            "authenticated",
            &iss,
            now() + 3600,
            "another-secret-another-secret-123",
        )),
        Some(token_with(
            "not-a-uuid",
            "authenticated",
            &iss,
            now() + 3600,
            SECRET,
        )),
    ];
    for t in cases {
        let (s, _, _) = call(&app, "GET", "/v1/friends", t.as_deref(), None, None).await;
        assert_eq!(s, StatusCode::UNAUTHORIZED, "token {t:?}");
    }
}

#[tokio::test]
async fn bad_input_is_refused() {
    let Some(app) = app().await else { return };
    let t = token(Uuid::new_v4());
    let bad_spots = [
        json!({"s": "g30:41:17:21"}), // text, not packed
        json!({"s": -1}),
        json!({"s": 9}),           // sub-spot 9 does not exist
        json!({"s": 268_435_456}), // grid version 1: unknown
        json!({"s": 1.5}),
        json!({"s": 4_294_967_296_i64}), // over 32 bits
        json!({"spot": 5}),              // old field name
        json!({}),
    ];
    for b in bad_spots {
        let (s, _, _) = call(&app, "PUT", "/v1/me/spot", Some(&t), Some(b.clone()), None).await;
        assert!(s.is_client_error(), "{b}");
    }
    let (s, _, _) = call(
        &app,
        "PUT",
        "/v1/me/viewers",
        Some(&t),
        Some(json!({"v": ["x"]})),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let many: Vec<String> = (0..501).map(|_| Uuid::new_v4().to_string()).collect();
    let (s, _, _) = call(
        &app,
        "PUT",
        "/v1/me/viewers",
        Some(&t),
        Some(json!({"v": many})),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
}
