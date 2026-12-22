//! Load test: the "heavy map use" mix from docs/presence-service.md.
//!
//! Start the service with `SUPABASE_URL=https://load.test` and
//! `SUPABASE_JWT_SECRET=load-test-secret-load-test-secret!`, then:
//!
//! ```text
//! cargo run --release --example load -- <base url> <users> <seconds> <concurrency> [rate per second]
//! ```
//!
//! Every user shares with 8 random friends. Requests: 57% friend polls (with
//! ETag), 43% spot writes. No rate = as fast as possible (capacity).

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use jsonwebtoken::{encode, EncodingKey, Header};
use serde_json::json;
use tokio::sync::Mutex;
use uuid::Uuid;

const SECRET: &str = "load-test-secret-load-test-secret!";
const ISS: &str = "https://load.test/auth/v1";

/// Small deterministic generator, so runs are comparable.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn token(user: Uuid) -> String {
    let exp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
        + 7200;
    encode(
        &Header::default(),
        &json!({"sub": user.to_string(), "aud": "authenticated", "iss": ISS, "exp": exp}),
        &EncodingKey::from_secret(SECRET.as_bytes()),
    )
    .unwrap()
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let base = args
        .get(1)
        .cloned()
        .unwrap_or_else(|| "http://127.0.0.1:8080".into());
    let users: usize = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(10_000);
    let secs: u64 = args.get(3).and_then(|v| v.parse().ok()).unwrap_or(30);
    let conc: usize = args.get(4).and_then(|v| v.parse().ok()).unwrap_or(64);
    let rate: Option<f64> = args.get(5).and_then(|v| v.parse().ok());

    let http = reqwest::Client::builder()
        .pool_max_idle_per_host(conc)
        .build()
        .unwrap();
    let ids: Vec<Uuid> = (0..users).map(|_| Uuid::new_v4()).collect();
    let tokens: Arc<Vec<String>> = Arc::new(ids.iter().map(|&u| token(u)).collect());

    // Setup: viewers and a first spot for everyone.
    eprintln!("setup: {users} users, 8 friends each");
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let plans: Vec<Vec<String>> = (0..users)
        .map(|_| (0..8).map(|_| ids[rng.below(users)].to_string()).collect())
        .collect();
    let plans = Arc::new(plans);
    let next = Arc::new(AtomicU64::new(0));
    let mut set = Vec::new();
    for _ in 0..conc {
        let (http, base, tokens, plans, next) = (
            http.clone(),
            base.clone(),
            tokens.clone(),
            plans.clone(),
            next.clone(),
        );
        set.push(tokio::spawn(async move {
            loop {
                let i = next.fetch_add(1, Ordering::Relaxed) as usize;
                if i >= tokens.len() {
                    break;
                }
                let auth = format!("Bearer {}", tokens[i]);
                http.put(format!("{base}/v1/me/viewers"))
                    .header("authorization", &auth)
                    .json(&json!({"v": plans[i]}))
                    .send()
                    .await
                    .unwrap();
                http.put(format!("{base}/v1/me/spot"))
                    .header("authorization", &auth)
                    .json(&json!({"s": ((i % 90) << 16) | ((i % 70) << 4) | 4}))
                    .send()
                    .await
                    .unwrap();
            }
        }));
    }
    for t in set {
        t.await.unwrap();
    }

    // Run.
    eprintln!(
        "run: {secs}s, concurrency {conc}, rate {}",
        rate.map_or("max".into(), |r| format!("{r}/s"))
    );
    let deadline = Instant::now() + Duration::from_secs(secs);
    let start = Instant::now();
    let issued = Arc::new(AtomicU64::new(0));
    let errors = Arc::new(AtomicU64::new(0));
    let lat = Arc::new(Mutex::new(Vec::<u32>::new()));
    let mut set = Vec::new();
    for w in 0..conc {
        let (http, base, tokens, issued, errors, lat) = (
            http.clone(),
            base.clone(),
            tokens.clone(),
            issued.clone(),
            errors.clone(),
            lat.clone(),
        );
        set.push(tokio::spawn(async move {
            let mut rng = Rng(0x1234_5678 + w as u64 * 7919);
            let mut local = Vec::new();
            let mut etags: std::collections::HashMap<usize, String> = Default::default();
            while Instant::now() < deadline {
                let n = issued.fetch_add(1, Ordering::Relaxed);
                if let Some(r) = rate {
                    let due = start + Duration::from_secs_f64(n as f64 / r);
                    if due > deadline {
                        break;
                    }
                    tokio::time::sleep_until(due.into()).await;
                }
                let i = rng.below(tokens.len());
                let auth = format!("Bearer {}", tokens[i]);
                let t0 = Instant::now();
                let ok = if rng.below(100) < 57 {
                    let mut req = http
                        .get(format!("{base}/v1/friends"))
                        .header("authorization", &auth);
                    if let Some(e) = etags.get(&i) {
                        req = req.header("if-none-match", e);
                    }
                    match req.send().await {
                        Ok(r) if r.status().is_success() || r.status().as_u16() == 304 => {
                            if let Some(e) = r.headers().get("etag") {
                                etags.insert(i, e.to_str().unwrap().to_owned());
                            }
                            let _ = r.bytes().await;
                            true
                        }
                        _ => false,
                    }
                } else {
                    let spot = (rng.below(90) << 16) | (rng.below(70) << 4) | rng.below(9);
                    matches!(
                        http.put(format!("{base}/v1/me/spot")).header("authorization", &auth)
                            .json(&json!({"s": spot})).send().await,
                        Ok(r) if r.status().is_success()
                    )
                };
                if !ok {
                    errors.fetch_add(1, Ordering::Relaxed);
                }
                local.push(t0.elapsed().as_micros() as u32);
            }
            lat.lock().await.extend(local);
        }));
    }
    for t in set {
        t.await.unwrap();
    }
    let took = start.elapsed().as_secs_f64();
    let mut l = lat.lock().await.clone();
    l.sort_unstable();
    let pct = |p: f64| {
        l.get(((l.len() as f64 * p) as usize).min(l.len().saturating_sub(1)))
            .copied()
            .unwrap_or(0) as f64
            / 1000.0
    };
    println!(
        "requests {}  errors {}  throughput {:.0}/s  latency ms p50 {:.1} p95 {:.1} p99 {:.1} max {:.1}",
        l.len(), errors.load(Ordering::Relaxed), l.len() as f64 / took, pct(0.5), pct(0.95), pct(0.99), pct(1.0)
    );
}
