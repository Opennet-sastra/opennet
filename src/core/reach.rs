//! Gets a request to Supabase also where a network blocks `supabase.co`, as
//! Indian providers did in 2026.
//!
//! If no connection can be made, the request is tried once more, then through
//! the opennet website, which passes it on (`vercel.json` in the website's
//! repository). Only failed *connections* count: nothing was sent then, so no
//! request ever arrives twice.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use reqwest::{Client, Error, Request, RequestBuilder, Response, Url};

use super::supabase::SupabaseConfig;

const BACKUP: &str = "https://opennet.punith.tech/supabase";

/// The direct way failed and the backup worked: use the backup first for as
/// long as the app runs.
static USE_BACKUP: AtomicBool = AtomicBool::new(false);

pub(crate) trait Reach {
    /// `send`, with the backup route for requests to Supabase.
    async fn reach(self) -> Result<Response, Error>;
}

impl Reach for RequestBuilder {
    async fn reach(self) -> Result<Response, Error> {
        let (client, request) = self.build_split();
        let request = request?;
        let backup = (!super::demo::active())
            .then(SupabaseConfig::from_build_env)
            .flatten()
            .and_then(|cfg| through(request.url(), &cfg.url, BACKUP));
        send(&client, request, backup, &USE_BACKUP).await
    }
}

/// `url` with `from` replaced by `to`. `None` if it isn't below `from`.
fn through(url: &Url, from: &str, to: &str) -> Option<Url> {
    let rest = url.as_str().strip_prefix(from)?;
    rest.starts_with('/')
        .then(|| Url::parse(&format!("{to}{rest}")).ok())?
}

async fn send(
    client: &Client,
    request: Request,
    backup: Option<Url>,
    use_backup: &AtomicBool,
) -> Result<Response, Error> {
    // A body that can't be copied (a stream) gets one try.
    let (Some(again), Some(url)) = (request.try_clone(), backup) else {
        return client.execute(request).await;
    };
    let mut detour = again.try_clone().expect("a copy can be copied");
    *detour.url_mut() = url;

    if use_backup.load(Ordering::Relaxed) {
        return match client.execute(detour).await {
            Err(e) if e.is_connect() => {
                use_backup.store(false, Ordering::Relaxed);
                client.execute(request).await
            }
            answer => answer,
        };
    }
    match client.execute(request).await {
        Err(e) if e.is_connect() => {}
        answer => return answer,
    }
    // The phone may be between two networks.
    tokio::time::sleep(Duration::from_millis(600)).await;
    let error = match client.execute(again).await {
        Err(e) if e.is_connect() => e,
        answer => return answer,
    };
    match client.execute(detour).await {
        Ok(answer) => {
            use_backup.store(true, Ordering::Relaxed);
            Ok(answer)
        }
        // Offline: the first error says it as well.
        Err(e) if e.is_connect() => Err(error),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    /// Answers every request with its own first line.
    async fn server() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let mut buffer = vec![0; 4096];
                let n = socket.read(&mut buffer).await.unwrap_or(0);
                let text = String::from_utf8_lossy(&buffer[..n]).into_owned();
                let line = text.lines().next().unwrap_or_default();
                let answer = format!(
                    "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{line}",
                    line.len()
                );
                let _ = socket.write_all(answer.as_bytes()).await;
            }
        });
        address
    }

    /// An address where nothing listens.
    async fn blocked() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        format!("http://{}", listener.local_addr().unwrap())
    }

    async fn post(direct: &str, backup: &str, use_backup: &AtomicBool) -> Result<String, Error> {
        let client = Client::builder().no_proxy().build().unwrap();
        let request = client
            .post(format!("{direct}/auth/v1/token?grant_type=id_token"))
            .body("{}")
            .build()
            .unwrap();
        let backup = through(request.url(), direct, &format!("{backup}/supabase"));
        send(&client, request, backup, use_backup)
            .await?
            .text()
            .await
    }

    #[tokio::test]
    async fn a_blocked_host_is_reached_through_the_backup() {
        let (direct, backup, flag) = (blocked().await, server().await, AtomicBool::new(false));
        for _ in 0..2 {
            assert_eq!(
                post(&direct, &backup, &flag).await.unwrap(),
                "POST /supabase/auth/v1/token?grant_type=id_token HTTP/1.1"
            );
            assert!(flag.load(Ordering::Relaxed), "remembered");
        }
    }

    #[tokio::test]
    async fn an_open_host_never_takes_the_backup() {
        let (direct, flag) = (server().await, AtomicBool::new(false));
        let line = post(&direct, &blocked().await, &flag).await.unwrap();
        assert_eq!(line, "POST /auth/v1/token?grant_type=id_token HTTP/1.1");
        assert!(!flag.load(Ordering::Relaxed));
    }

    #[tokio::test]
    async fn a_lost_backup_goes_back_to_the_direct_way() {
        let (direct, flag) = (server().await, AtomicBool::new(true));
        assert!(post(&direct, &blocked().await, &flag).await.is_ok());
        assert!(!flag.load(Ordering::Relaxed));
    }

    #[tokio::test]
    async fn offline_is_an_error() {
        let flag = AtomicBool::new(false);
        let answer = post(&blocked().await, &blocked().await, &flag).await;
        assert!(answer.unwrap_err().is_connect());
        assert!(!flag.load(Ordering::Relaxed));
    }

    #[test]
    fn only_addresses_of_the_project_are_changed() {
        let url = |s: &str| Url::parse(s).unwrap();
        let ours = "https://x.supabase.co";
        assert_eq!(
            through(&url("https://x.supabase.co/rest/v1/a?b=c"), ours, BACKUP),
            Some(url("https://opennet.punith.tech/supabase/rest/v1/a?b=c"))
        );
        assert_eq!(
            through(&url("https://x.supabase.com/a"), ours, BACKUP),
            None
        );
        assert_eq!(through(&url("https://github.com/a"), ours, BACKUP), None);
    }
}
