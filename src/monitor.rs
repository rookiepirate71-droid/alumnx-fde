use serde::Serialize;
use std::{
    collections::VecDeque,
    sync::RwLock,
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::sync::broadcast;
use uuid::Uuid;

const RING_CAP: usize = 250;

#[derive(Clone, Debug, Serialize)]
pub struct ApiEvent {
    pub id: String,
    #[serde(skip_serializing)]
    pub owner_hash: [u8; 32],
    pub ts_ms: u64,
    pub route: String,
    pub method: String,
    pub status: u16,
    pub latency_ms: u64,
    pub provider: String,
    pub model: String,
    pub fallback_used: bool,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub nano_usd: u64,
}

pub struct Monitor {
    ring: RwLock<VecDeque<ApiEvent>>,
    tx: broadcast::Sender<ApiEvent>,
}

impl Monitor {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(128);
        Self {
            ring: RwLock::new(VecDeque::with_capacity(RING_CAP)),
            tx,
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<ApiEvent> {
        self.tx.subscribe()
    }

    pub fn emit(
        &self,
        owner_hash: [u8; 32],
        route: &str,
        method: &str,
        status: u16,
        latency_ms: u64,
        provider: &str,
        model: &str,
        fallback_used: bool,
        input_tokens: u64,
        output_tokens: u64,
        nano_usd: u64,
    ) -> ApiEvent {
        let ts_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let ev = ApiEvent {
            id: Uuid::new_v4().to_string(),
            owner_hash,
            ts_ms,
            route: route.to_string(),
            method: method.to_string(),
            status,
            latency_ms,
            provider: provider.to_string(),
            model: model.to_string(),
            fallback_used,
            input_tokens,
            output_tokens,
            nano_usd,
        };
        {
            let mut ring = self.ring.write().unwrap();
            if ring.len() >= RING_CAP {
                ring.pop_front();
            }
            ring.push_back(ev.clone());
        }
        let _ = self.tx.send(ev.clone());
        ev
    }

    /// Returns recent events strictly scoped to the requesting session/user's owner_hash.
    pub fn recent_for_owner(&self, owner_hash: [u8; 32], limit: usize) -> Vec<ApiEvent> {
        let ring = self.ring.read().unwrap();
        ring.iter()
            .rev()
            .filter(|e| e.owner_hash == owner_hash)
            .take(limit)
            .cloned()
            .collect()
    }
}
