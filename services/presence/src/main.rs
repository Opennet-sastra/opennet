//! Configuration comes from the environment:
//!
//! | Variable | Meaning |
//! |---|---|
//! | `SUPABASE_URL` | Project URL, e.g. `https://abc.supabase.co` (required). |
//! | `SUPABASE_JWT_SECRET` | Legacy HS256 secret, if tokens are signed with it. |
//! | `SUPABASE_JWKS` | `0` to skip the project's JWKS (default on). |
//! | `PRESENCE_MONGO_URI` | Default `mongodb://127.0.0.1:27017`. |
//! | `PRESENCE_MONGO_URI_FILE` | A file holding the URI instead (an Atlas URI has a password: keep it out of the environment, command lines and logs). |
//! | `PRESENCE_DB` | Default `opennet`. |
//! | `PRESENCE_BIND` | Default `0.0.0.0:8080`. |

use std::sync::Arc;

use opennet_presence::api::{router, App};
use opennet_presence::auth::Verifier;
use opennet_presence::limit::Limiter;
use opennet_presence::store::Store;

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

#[tokio::main]
async fn main() {
    let supabase = env("SUPABASE_URL").expect("SUPABASE_URL is required");
    let secret = env("SUPABASE_JWT_SECRET");
    let use_jwks = env("SUPABASE_JWKS").as_deref() != Some("0");
    let mongo = match env("PRESENCE_MONGO_URI_FILE") {
        Some(path) => std::fs::read_to_string(&path)
            .map(|s| s.trim().to_owned())
            .unwrap_or_else(|e| panic!("could not read PRESENCE_MONGO_URI_FILE ({path}): {e}")),
        None => env("PRESENCE_MONGO_URI").unwrap_or_else(|| "mongodb://127.0.0.1:27017".into()),
    };
    let db = env("PRESENCE_DB").unwrap_or_else(|| "opennet".into());
    let bind = env("PRESENCE_BIND").unwrap_or_else(|| "0.0.0.0:8080".into());

    let store = Store::connect(&mongo, &db)
        .await
        // The error never contains the password; the URI is not printed.
        .unwrap_or_else(|e| panic!("could not connect to MongoDB: {}", e.kind));
    let app = Arc::new(App {
        store,
        verifier: Verifier::new(&supabase, secret.as_deref(), use_jwks),
        limiter: Limiter::default(),
    });
    let listener = tokio::net::TcpListener::bind(&bind)
        .await
        .expect("could not bind");
    eprintln!("presence: listening on {bind}");
    axum::serve(listener, router(app))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .expect("server error");
}
