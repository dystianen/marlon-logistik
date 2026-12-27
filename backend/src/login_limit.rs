//! Locks an email out for a while after too many wrong passwords.

use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

pub const MAX_FAILURES: u32 = 5;
pub const LOCK_FOR: Duration = Duration::from_secs(15 * 60);

#[derive(Default)]
pub struct LoginLimiter {
    /// email → (failures in a row, time of the last failure)
    failures: Mutex<HashMap<String, (u32, Instant)>>,
}

impl LoginLimiter {
    /// `true` while `email` is locked out.
    pub fn is_locked(&self, email: &str) -> bool {
        let mut map = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        match map.get(email) {
            Some((_, at)) if at.elapsed() >= LOCK_FOR => {
                map.remove(email);
                false
            }
            Some((n, _)) => *n >= MAX_FAILURES,
            None => false,
        }
    }

    pub fn record_failure(&self, email: &str) {
        let mut map = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        let entry = map.entry(email.to_string()).or_insert((0, Instant::now()));
        if entry.1.elapsed() >= LOCK_FOR {
            entry.0 = 0;
        }
        entry.0 += 1;
        entry.1 = Instant::now();
    }

    pub fn reset(&self, email: &str) {
        self.failures
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(email);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locks_after_max_failures_and_resets() {
        let l = LoginLimiter::default();
        for _ in 0..MAX_FAILURES - 1 {
            l.record_failure("a@x.id");
        }
        assert!(!l.is_locked("a@x.id"));
        l.record_failure("a@x.id");
        assert!(l.is_locked("a@x.id"));
        assert!(!l.is_locked("b@x.id"));
        l.reset("a@x.id");
        assert!(!l.is_locked("a@x.id"));
    }
}
