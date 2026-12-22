//! Per-user rate limits in memory: fixed 10-minute windows. One process holds
//! all counters, which is enough for one server; several servers would each
//! allow the full budget.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use uuid::Uuid;

pub const WINDOW: Duration = Duration::from_secs(600);
pub const MAX_WRITES: u32 = 120;
pub const MAX_READS: u32 = 600;

#[derive(Clone, Copy)]
pub enum Kind {
    Read,
    Write,
}

#[derive(Default)]
pub struct Limiter {
    users: Mutex<HashMap<Uuid, Window>>,
}

struct Window {
    start: Instant,
    reads: u32,
    writes: u32,
}

impl Limiter {
    /// Counts one request; false once the user is over the budget.
    pub fn allow(&self, user: Uuid, kind: Kind) -> bool {
        let mut users = self.users.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        if users.len() > 50_000 {
            users.retain(|_, w| now.duration_since(w.start) < WINDOW);
        }
        let w = users.entry(user).or_insert(Window {
            start: now,
            reads: 0,
            writes: 0,
        });
        if now.duration_since(w.start) >= WINDOW {
            *w = Window {
                start: now,
                reads: 0,
                writes: 0,
            };
        }
        let (count, max) = match kind {
            Kind::Read => (&mut w.reads, MAX_READS),
            Kind::Write => (&mut w.writes, MAX_WRITES),
        };
        *count += 1;
        *count <= max
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budget_is_per_user_and_kind() {
        let l = Limiter::default();
        let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
        for _ in 0..MAX_WRITES {
            assert!(l.allow(a, Kind::Write));
        }
        assert!(!l.allow(a, Kind::Write));
        assert!(l.allow(a, Kind::Read));
        assert!(l.allow(b, Kind::Write));
    }
}
