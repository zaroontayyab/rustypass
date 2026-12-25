use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use std::sync::Mutex;
use tokio::time::sleep;

pub struct AutoLockManager {
    enabled: Arc<AtomicBool>,
    timeout_seconds: Arc<Mutex<Option<u64>>>,
    last_activity: Arc<Mutex<Instant>>,
    locked: Arc<AtomicBool>,
}

impl AutoLockManager {
    pub fn new() -> Self {
        Self {
            enabled: Arc::new(AtomicBool::new(false)),
            timeout_seconds: Arc::new(Mutex::new(None)),
            last_activity: Arc::new(Mutex::new(Instant::now())),
            locked: Arc::new(AtomicBool::new(true)),
        }
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::SeqCst);
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::SeqCst)
    }

    pub async fn set_timeout_seconds(&self, seconds: Option<u64>) {
        *self.timeout_seconds.lock().unwrap() = seconds;
    }

    pub async fn get_timeout_seconds(&self) -> Option<u64> {
        *self.timeout_seconds.lock().unwrap()
    }

    pub fn record_activity(&self) {
        *self.last_activity.lock().expect("activity lock") = Instant::now();
    }

    pub fn set_locked(&self, locked: bool) {
        self.locked.store(locked, Ordering::SeqCst);
    }

    pub fn is_locked(&self) -> bool {
        self.locked.load(Ordering::SeqCst)
    }

    pub async fn should_lock(&self) -> bool {
        if !self.is_enabled() {
            return false;
        }
        if self.is_locked() {
            return false;
        }
        let timeout = match self.get_timeout_seconds().await {
            Some(t) => t,
            None => return false,
        };
        let last = *self.last_activity.lock().expect("activity lock");
        last.elapsed() >= Duration::from_secs(timeout)
    }

    pub async fn start_monitor<F>(&self, on_lock: F)
    where
        F: Fn() + Send + Sync + 'static + Clone,
    {
        let enabled = self.enabled.clone();
        let timeout_seconds = self.timeout_seconds.clone();
        let last_activity = self.last_activity.clone();
        let locked = self.locked.clone();

        tokio::spawn(async move {
            loop {
                sleep(Duration::from_secs(10)).await;
                if !enabled.load(Ordering::SeqCst) {
                    continue;
                }
                let timeout = match *timeout_seconds.lock().unwrap() {
                    Some(t) => t,
                    None => continue,
                };
                if timeout == 0 {
                    continue;
                }
                let last = *last_activity.lock().expect("activity lock");
                if last.elapsed() >= Duration::from_secs(timeout) {
                    if !locked.load(Ordering::SeqCst) {
                        locked.store(true, Ordering::SeqCst);
                        on_lock();
                    }
                }
            }
        });
    }
}

impl Default for AutoLockManager {
    fn default() -> Self {
        Self::new()
    }
}
