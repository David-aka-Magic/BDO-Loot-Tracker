use crate::parser::{LootEvent, RareDropEntry, SessionStats};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;

/// The main session tracker that accumulates loot events
#[derive(Debug)]
pub struct SessionTracker {
    inner: Mutex<SessionInner>,
}

#[derive(Debug, Serialize, Deserialize)]
struct SessionInner {
    is_running: bool,
    start_time: Option<chrono::DateTime<Local>>,
    total_trash: u64,
    total_silver: u64,
    rare_drops: Vec<RareDropEntry>,
    trash_items: HashMap<String, u64>,
    /// History of events for potential export
    event_log: Vec<LootEvent>,
}

impl Default for SessionInner {
    fn default() -> Self {
        Self {
            is_running: false,
            start_time: None,
            total_trash: 0,
            total_silver: 0,
            rare_drops: Vec::new(),
            trash_items: HashMap::new(),
            event_log: Vec::new(),
        }
    }
}

impl SessionTracker {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(SessionInner::default()),
        }
    }

    /// Start a new grind session (resets all counters)
    pub fn start_session(&self) {
        let mut inner = self.inner.lock().unwrap();
        *inner = SessionInner {
            is_running: true,
            start_time: Some(Local::now()),
            ..Default::default()
        };
        log::info!("Grind session started");
    }

    /// Stop the current session
    pub fn stop_session(&self) {
        let mut inner = self.inner.lock().unwrap();
        inner.is_running = false;
        log::info!("Grind session stopped");
    }

    /// Check if a session is currently running
    pub fn is_running(&self) -> bool {
        self.inner.lock().unwrap().is_running
    }

    /// Process a batch of loot events from the latest OCR scan
    pub fn process_events(&self, events: Vec<LootEvent>) {
        let mut inner = self.inner.lock().unwrap();
        if !inner.is_running {
            return;
        }

        for event in events {
            match &event {
                LootEvent::TrashDrop {
                    item_name,
                    quantity,
                    ..
                } => {
                    inner.total_trash += quantity;
                    *inner.trash_items.entry(item_name.clone()).or_insert(0) += quantity;
                }
                LootEvent::RareDrop {
                    item_name,
                    quantity,
                    timestamp,
                } => {
                    inner.rare_drops.push(RareDropEntry {
                        item_name: item_name.clone(),
                        quantity: *quantity,
                        timestamp: *timestamp,
                    });
                    log::info!("🎉 Rare drop: {} x{}", item_name, quantity);
                }
                LootEvent::SilverEarned { amount, .. } => {
                    inner.total_silver += amount;
                }
            }
            inner.event_log.push(event);
        }
    }

    /// Get current session statistics
    pub fn get_stats(&self) -> SessionStats {
        let inner = self.inner.lock().unwrap();

        let elapsed = inner
            .start_time
            .map(|start| {
                let now = Local::now();
                (now - start).num_milliseconds() as f64 / 1000.0
            })
            .unwrap_or(0.0);

        SessionStats {
            total_trash: inner.total_trash,
            total_silver: inner.total_silver,
            rare_drops: inner.rare_drops.clone(),
            trash_items: inner.trash_items.clone(),
            start_time: inner.start_time,
            elapsed_seconds: elapsed,
        }
    }

    /// Reset session without stopping (clear counters but keep running)
    pub fn reset(&self) {
        let mut inner = self.inner.lock().unwrap();
        let was_running = inner.is_running;
        *inner = SessionInner {
            is_running: was_running,
            start_time: if was_running { Some(Local::now()) } else { None },
            ..Default::default()
        };
    }
}