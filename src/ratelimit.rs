use serde::Serialize;
use std::{
    collections::{HashMap, VecDeque},
    sync::Mutex,
    time::{Duration, Instant},
};

/// Comfortable easy per-minute request limit per session/user (chat/resume).
pub const RPM_LIMIT: usize = 20;
/// 400,000-token sliding window budget (input + output tokens) matching the free DeepSeek 400k class.
pub const TOKEN_BUDGET_LIMIT: u64 = 400_000;
/// Per-owner/per-endpoint burst cap for abuse-prone endpoints (magic-link,
/// email signin/signup, POST /api/keys, /api/mcp/probe) — OWASP LLM06:2026.
pub const AUTH_BURST_LIMIT: usize = 10;
const RPM_WINDOW: Duration = Duration::from_secs(60);
const TOKEN_WINDOW: Duration = Duration::from_secs(3600);
const AUTH_BURST_WINDOW: Duration = Duration::from_secs(60);
/// Never discard live limits to admit a new identity. Throttle full-map sweeps
/// so saturated traffic does not turn every lookup into a linear scan.
const MAX_BUCKETS: usize = 10_000;
const SWEEP: Duration = Duration::from_secs(5);

struct Store<K, V> {
    entries: HashMap<K, V>,
    swept: Option<Instant>,
}

impl<K: Eq + std::hash::Hash, V: Default> Store<K, V> {
    fn new() -> Self {
        Self { entries: HashMap::new(), swept: None }
    }

    fn admit(&mut self, key: K, now: Instant, live: impl Fn(&V) -> bool) -> Option<&mut V> {
        if self.entries.len() >= MAX_BUCKETS && !self.entries.contains_key(&key) {
            if self.swept.is_none_or(|last| now.duration_since(last) >= SWEEP) {
                self.entries.retain(|_, value| live(value));
                self.swept = Some(now);
            }
            if self.entries.len() >= MAX_BUCKETS {
                return None;
            }
        }
        Some(self.entries.entry(key).or_default())
    }
}

fn seconds(d: Duration) -> u64 {
    (d.as_secs() + u64::from(d.subsec_nanos() != 0)).max(1)
}

#[derive(Clone, Debug, Serialize)]
pub struct RateStatus {
    pub rpm_limit: usize,
    pub rpm_used: usize,
    pub rpm_remaining: usize,
    pub reset_in_secs: u64,
    pub token_limit: u64,
    pub tokens_used: u64,
    pub tokens_remaining: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct BurstStatus {
    pub limit: usize,
    pub used: usize,
    pub remaining: usize,
    pub reset_in_secs: u64,
}

#[derive(Default)]
struct Bucket {
    requests: VecDeque<Instant>,
    token_events: VecDeque<(Instant, u64)>,
}

impl Bucket {
    fn prune(&mut self, now: Instant) {
        while let Some(&t) = self.requests.front() {
            if now.duration_since(t) >= RPM_WINDOW {
                self.requests.pop_front();
            } else {
                break;
            }
        }
        while let Some(&(t, _)) = self.token_events.front() {
            if now.duration_since(t) >= TOKEN_WINDOW {
                self.token_events.pop_front();
            } else {
                break;
            }
        }
    }

    fn status(&self, now: Instant) -> RateStatus {
        let rpm_used = self.requests.len();
        let tokens_used = self.token_events.iter().fold(0u64, |sum, (_, n)| sum.saturating_add(*n));
        let mut reset_in_secs = self
            .requests
            .front()
            .map(|&t| seconds(RPM_WINDOW.saturating_sub(now.duration_since(t))))
            .unwrap_or(60);
        if tokens_used >= TOKEN_BUDGET_LIMIT {
            let mut remaining = tokens_used;
            for &(when, count) in &self.token_events {
                remaining = remaining.saturating_sub(count);
                if remaining < TOKEN_BUDGET_LIMIT {
                    let wait = seconds(TOKEN_WINDOW.saturating_sub(now.duration_since(when)));
                    reset_in_secs = if rpm_used >= RPM_LIMIT { wait.max(reset_in_secs) } else { wait };
                    break;
                }
            }
        }
        RateStatus {
            rpm_limit: RPM_LIMIT,
            rpm_used,
            rpm_remaining: RPM_LIMIT.saturating_sub(rpm_used),
            reset_in_secs,
            token_limit: TOKEN_BUDGET_LIMIT,
            tokens_used,
            tokens_remaining: TOKEN_BUDGET_LIMIT.saturating_sub(tokens_used),
        }
    }

    fn has_recent_activity(&self, now: Instant) -> bool {
        self.requests.back().is_some_and(|&t| now.duration_since(t) < RPM_WINDOW)
            || self.token_events.back().is_some_and(|&(t, _)| now.duration_since(t) < TOKEN_WINDOW)
    }
}

pub struct RateLimiter {
    buckets: Mutex<Store<[u8; 32], Bucket>>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self {
            buckets: Mutex::new(Store::new()),
        }
    }

    /// Checks both RPM and the 400k token sliding budget before executing an AI request.
    pub fn check_and_consume_request(&self, owner: [u8; 32]) -> Result<RateStatus, RateStatus> {
        let mut map = self.buckets.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        let Some(b) = map.admit(owner, now, |b| b.has_recent_activity(now)) else {
            return Err(capacity_status(now));
        };
        b.prune(now);
        let st = b.status(now);
        if st.rpm_used >= RPM_LIMIT || st.tokens_used >= TOKEN_BUDGET_LIMIT {
            return Err(st);
        }
        b.requests.push_back(now);
        Ok(b.status(now))
    }

    /// Records actual input + output tokens consumed against the 400k token window.
    pub fn record_tokens(&self, owner: [u8; 32], tokens: u64) -> RateStatus {
        let mut map = self.buckets.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        let Some(b) = map.admit(owner, now, |b| b.has_recent_activity(now)) else {
            return capacity_status(now);
        };
        b.prune(now);
        if tokens > 0 {
            b.token_events.push_back((now, tokens));
        }
        b.status(now)
    }

    /// Read-only view: never creates a bucket, so cookie-less scanners cannot
    /// grow the map (BUG-3).
    pub fn snapshot(&self, owner: [u8; 32]) -> RateStatus {
        let mut map = self.buckets.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        match map.entries.get_mut(&owner) {
            Some(b) => { b.prune(now); b.status(now) }
            None => Bucket::default().status(now),
        }
    }
}

fn capacity_status(now: Instant) -> RateStatus {
    RateStatus { rpm_remaining: 0, reset_in_secs: SWEEP.as_secs(), ..Bucket::default().status(now) }
}

/// Sliding-window burst limiter keyed by (owner_hash, route label).
pub struct BurstLimiter {
    buckets: Mutex<Store<([u8; 32], &'static str), VecDeque<Instant>>>,
}

impl BurstLimiter {
    pub fn new() -> Self {
        Self {
            buckets: Mutex::new(Store::new()),
        }
    }

    /// Consumes one token for `route`; `Err(status)` when the window is full.
    pub fn check(&self, owner: [u8; 32], route: &'static str) -> Result<BurstStatus, BurstStatus> {
        let mut map = self.buckets.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        let st = {
            let Some(q) = map.admit((owner, route), now, |q| {
                q.back().is_some_and(|&t| now.duration_since(t) < AUTH_BURST_WINDOW)
            }) else {
                return Err(BurstStatus { limit: AUTH_BURST_LIMIT, used: 0, remaining: 0, reset_in_secs: SWEEP.as_secs() });
            };
            while let Some(&t) = q.front() {
                if now.duration_since(t) >= AUTH_BURST_WINDOW {
                    q.pop_front();
                } else {
                    break;
                }
            }
            let used = q.len();
            let reset_in_secs = q
                .front()
                .map(|&t| seconds(AUTH_BURST_WINDOW.saturating_sub(now.duration_since(t))))
                .unwrap_or(AUTH_BURST_WINDOW.as_secs());
            if used >= AUTH_BURST_LIMIT {
                return Err(BurstStatus {
                    limit: AUTH_BURST_LIMIT,
                    used,
                    remaining: 0,
                    reset_in_secs,
                });
            }
            q.push_back(now);
            BurstStatus {
                limit: AUTH_BURST_LIMIT,
                used: used + 1,
                remaining: AUTH_BURST_LIMIT.saturating_sub(used + 1),
                reset_in_secs,
            }
        };
        Ok(st)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_rpm_and_400k_token_budget() {
        let rl = RateLimiter::new();
        let owner = [42u8; 32];
        for _ in 0..RPM_LIMIT {
            assert!(rl.check_and_consume_request(owner).is_ok());
        }
        // 21st request in 1 minute must be throttled
        assert!(rl.check_and_consume_request(owner).is_err());

        // Separate owner hitting 400k token budget must also be throttled
        let owner2 = [99u8; 32];
        let st = rl.record_tokens(owner2, TOKEN_BUDGET_LIMIT);
        assert_eq!(st.tokens_remaining, 0);
        assert!(rl.check_and_consume_request(owner2).is_err());
    }

    #[test]
    fn snapshot_is_read_only_and_never_inserts() {
        let rl = RateLimiter::new();
        let owner = [7u8; 32];
        let st = rl.snapshot(owner);
        assert_eq!(st.rpm_used, 0);
        assert_eq!(st.rpm_remaining, RPM_LIMIT);
        assert!(rl.buckets.lock().unwrap().entries.is_empty());
    }

    #[test]
    fn capacity_is_hard_and_preserves_live_owners() {
        let rl = RateLimiter::new();
        let bl = BurstLimiter::new();
        for i in 0..MAX_BUCKETS {
            let mut key = [0; 32];
            key[..8].copy_from_slice(&(i as u64).to_le_bytes());
            assert!(rl.check_and_consume_request(key).is_ok());
            assert!(bl.check(key, "login").is_ok());
        }
        assert!(rl.check_and_consume_request([255; 32]).is_err());
        assert!(bl.check([255; 32], "login").is_err());
        assert_eq!(rl.check_and_consume_request([0; 32]).unwrap().rpm_used, 2);
        assert_eq!(bl.check([0; 32], "login").unwrap().used, 2);
    }

    #[test]
    fn retry_waits_for_token_budget_and_snapshot_expires() {
        let rl = RateLimiter::new();
        let owner = [17; 32];
        rl.record_tokens(owner, TOKEN_BUDGET_LIMIT);
        assert!(rl.check_and_consume_request(owner).unwrap_err().reset_in_secs > 3500);
        let past = Instant::now() - TOKEN_WINDOW;
        let mut map = rl.buckets.lock().unwrap();
        let b = map.entries.get_mut(&owner).unwrap();
        b.requests.push_back(past);
        b.token_events[0].0 = past;
        drop(map);
        let status = rl.snapshot(owner);
        assert_eq!((status.rpm_used, status.tokens_used), (0, 0));
    }

    #[test]
    fn burst_cap_is_per_route_and_per_owner() {
        let bl = BurstLimiter::new();
        let owner = [1u8; 32];
        for _ in 0..AUTH_BURST_LIMIT {
            assert!(bl.check(owner, "/api/auth/magic-link").is_ok());
        }
        let err = bl.check(owner, "/api/auth/magic-link").unwrap_err();
        assert_eq!(err.remaining, 0);
        assert!(err.reset_in_secs >= 1);
        // A different route for the same owner is unaffected.
        assert!(bl.check(owner, "/api/mcp/probe").is_ok());
        // A different owner on the same route is unaffected.
        assert!(bl.check([2u8; 32], "/api/auth/magic-link").is_ok());
    }
}
