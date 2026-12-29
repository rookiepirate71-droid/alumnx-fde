use serde::Serialize;
use std::{
    collections::{HashMap, VecDeque},
    sync::Mutex,
    time::{Duration, Instant},
};

/// Comfortable easy per-minute request limit per session/user.
pub const RPM_LIMIT: usize = 20;
/// 400,000-token sliding window budget (input + output tokens) matching the free DeepSeek 400k class.
pub const TOKEN_BUDGET_LIMIT: u64 = 400_000;
const RPM_WINDOW: Duration = Duration::from_secs(60);
const TOKEN_WINDOW: Duration = Duration::from_secs(3600);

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
        let tokens_used: u64 = self.token_events.iter().map(|(_, n)| *n).sum();
        let reset_in_secs = self
            .requests
            .front()
            .map(|&t| RPM_WINDOW.saturating_sub(now.duration_since(t)).as_secs().max(1))
            .unwrap_or(60);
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
}

pub struct RateLimiter {
    buckets: Mutex<HashMap<[u8; 32], Bucket>>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self {
            buckets: Mutex::new(HashMap::new()),
        }
    }

    /// Checks both RPM and the 400k token sliding budget before executing an AI request.
    pub fn check_and_consume_request(&self, owner: [u8; 32]) -> Result<RateStatus, RateStatus> {
        let now = Instant::now();
        let mut map = self.buckets.lock().unwrap();
        let b = map.entry(owner).or_default();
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
        let now = Instant::now();
        let mut map = self.buckets.lock().unwrap();
        let b = map.entry(owner).or_default();
        b.prune(now);
        if tokens > 0 {
            b.token_events.push_back((now, tokens));
        }
        b.status(now)
    }

    pub fn snapshot(&self, owner: [u8; 32]) -> RateStatus {
        let now = Instant::now();
        let mut map = self.buckets.lock().unwrap();
        let b = map.entry(owner).or_default();
        b.prune(now);
        b.status(now)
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
}
