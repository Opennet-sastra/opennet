//! MongoDB: one tiny document per student in `presence`.
//!
//! ```js
//! { _id: UUID(16 bytes), s: Int32, t: Date, v: [UUID, ...] }
//! ```
//!
//! | Field | Meaning | Size |
//! |---|---|---|
//! | `_id` | the student (Supabase user id), binary UUID | 16 bytes, not 36 as text |
//! | `s` | grid spot packed in one integer (`spot.rs`); absent = ghost | 4 bytes |
//! | `t` | last write; the TTL index deletes the doc 30 min later | 8 bytes |
//! | `v` | viewers: who may see me, binary UUIDs | 16 bytes each |
//!
//! Field names are one letter because BSON stores every name in every
//! document. Names, photos and coordinates are never stored: the phone has
//! the names, and computes the grid itself.
//!
//! - `t` has a TTL index. The TTL monitor runs about once a minute, so reads
//!   also filter on `t` to be exact.
//! - `v` has a multikey index: "everyone who lists me" is one index lookup.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use futures_util::TryStreamExt;
use mongodb::bson::{doc, Bson, DateTime, Document};
use mongodb::options::IndexOptions;
use mongodb::{Collection, IndexModel};
use uuid::Uuid;

/// A spot is shown for this long after its last write (same as Supabase today).
pub const FRESH: Duration = Duration::from_secs(30 * 60);

#[derive(Clone)]
pub struct Store {
    presence: Collection<Document>,
}

/// One friend in a `GET /v1/friends` reply: `{"i": "<uuid>", "s": 2687255, "t": 1766398800}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
pub struct Friend {
    /// The friend's user id.
    pub i: Uuid,
    /// Packed grid spot; absent = the friend turned sharing off (ghost).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub s: Option<i32>,
    /// Unix seconds of the last write.
    pub t: i64,
}

/// A user id as BSON: binary subtype 4, 16 bytes.
fn id(u: Uuid) -> Bson {
    mongodb::bson::Uuid::from_bytes(u.into_bytes()).into()
}

fn uuid_of(b: &Bson) -> Option<Uuid> {
    match b {
        Bson::Binary(bin) => Uuid::from_slice(&bin.bytes).ok(),
        _ => None,
    }
}

impl Store {
    pub async fn connect(uri: &str, database: &str) -> mongodb::error::Result<Self> {
        let client = mongodb::Client::with_uri_str(uri).await?;
        let store = Self {
            presence: client.database(database).collection("presence"),
        };
        store.ensure_indexes().await?;
        Ok(store)
    }

    async fn ensure_indexes(&self) -> mongodb::error::Result<()> {
        let ttl = IndexModel::builder()
            .keys(doc! { "t": 1 })
            .options(IndexOptions::builder().expire_after(FRESH).build())
            .build();
        let viewers = IndexModel::builder().keys(doc! { "v": 1 }).build();
        self.presence.create_indexes([ttl, viewers]).await?;
        Ok(())
    }

    /// Sets (or, with `None`, clears: ghost) my spot, stamped now.
    pub async fn set_spot(&self, me: Uuid, spot: Option<i32>) -> mongodb::error::Result<()> {
        let now = DateTime::now();
        let update = match spot {
            Some(s) => doc! { "$set": { "s": s, "t": now } },
            None => doc! { "$set": { "t": now }, "$unset": { "s": "" } },
        };
        self.presence
            .update_one(doc! { "_id": id(me) }, update)
            .upsert(true)
            .await?;
        Ok(())
    }

    /// Replaces who may see me.
    pub async fn set_viewers(&self, me: Uuid, viewers: &[Uuid]) -> mongodb::error::Result<()> {
        let ids: Vec<Bson> = viewers.iter().map(|&u| id(u)).collect();
        self.presence
            .update_one(doc! { "_id": id(me) }, doc! { "$set": { "v": ids } })
            .upsert(true)
            .await?;
        Ok(())
    }

    /// Everyone who lists me as a viewer and wrote in the last 30 minutes,
    /// sorted by id here rather than by the database.
    pub async fn friends(&self, me: Uuid) -> mongodb::error::Result<Vec<Friend>> {
        let cutoff = DateTime::from_millis(now_ms() - FRESH.as_millis() as i64);
        let mut cursor = self
            .presence
            .find(doc! { "v": id(me), "t": { "$gt": cutoff } })
            .projection(doc! { "s": 1, "t": 1 })
            .await?;
        let mut out = Vec::new();
        while let Some(d) = cursor.try_next().await? {
            let Some(i) = d.get("_id").and_then(uuid_of) else {
                continue;
            };
            let Ok(t) = d.get_datetime("t") else {
                continue;
            };
            out.push(Friend {
                i,
                s: d.get_i32("s").ok(),
                t: t.timestamp_millis() / 1000,
            });
        }
        out.sort_unstable_by_key(|f| f.i);
        Ok(out)
    }

    /// Deletes my document (sign-out, account deletion).
    pub async fn delete(&self, me: Uuid) -> mongodb::error::Result<()> {
        self.presence.delete_one(doc! { "_id": id(me) }).await?;
        Ok(())
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}
