//! Sliding window: at most `limit` calls per `window` milliseconds,
//! tracked as timestamps.
use crate::RateResult;
use std::collections::VecDeque;
use std::time::Instant;

/// A sliding-window limiter over a real-time clock.
pub struct SlidingWindow {
    limit: usize,
    window_ms: u64,
    stamps: VecDeque<Instant>,
}

impl SlidingWindow {
    /// At most `limit` calls in any `window_ms` window.
    pub fn new(limit: usize, window_ms: u64) -> Self {
        Self {
            limit,
            window_ms,
            stamps: VecDeque::new(),
        }
    }

    /// Records a call; throttled with the wait until the oldest stamp
    /// leaves the window.
    pub fn check(&mut self) -> RateResult {
        self.evict();
        if self.stamps.len() >= self.limit {
            let oldest = self.stamps.front().expect("limit >= 1 implies a stamp");
            let elapsed = oldest.elapsed().as_millis() as u64;
            let wait = self.window_ms.saturating_sub(elapsed);
            return RateResult::Throttled(wait);
        }
        self.stamps.push_back(Instant::now());
        RateResult::Ok
    }

    /// The calls recorded inside the current window.
    pub fn count(&mut self) -> usize {
        self.evict();
        self.stamps.len()
    }

    fn evict(&mut self) {
        let cutoff = Instant::now() - std::time::Duration::from_millis(self.window_ms);
        while let Some(oldest) = self.stamps.front() {
            if *oldest < cutoff {
                self.stamps.pop_front();
            } else {
                break;
            }
        }
    }
}

/// Manual-clock sliding window for deterministic tests.
#[derive(Debug)]
pub struct ManualWindow {
    limit: usize,
    window_ms: u64,
    stamps: VecDeque<u64>,
    now: u64,
}

impl ManualWindow {
    /// At most `limit` calls in any `window_ms` window, starting at time
    /// zero.
    pub fn new(limit: usize, window_ms: u64) -> Self {
        Self {
            limit,
            window_ms,
            stamps: VecDeque::new(),
            now: 0,
        }
    }

    /// Moves the logical clock forward, evicting stale stamps.
    pub fn advance(&mut self, milliseconds: u64) {
        self.now += milliseconds;
        self.evict();
    }

    /// Records a call at the current logical time.
    pub fn check(&mut self) -> RateResult {
        self.evict();
        if self.stamps.len() >= self.limit {
            let oldest = *self.stamps.front().expect("limit >= 1 implies a stamp");
            let wait = self
                .window_ms
                .saturating_sub(self.now.saturating_sub(oldest));
            return RateResult::Throttled(wait);
        }
        self.stamps.push_back(self.now);
        RateResult::Ok
    }

    /// The stamps inside the current window.
    pub fn stamps(&self) -> &VecDeque<u64> {
        &self.stamps
    }

    fn evict(&mut self) {
        while let Some(oldest) = self.stamps.front() {
            if self.now.saturating_sub(*oldest) >= self.window_ms {
                self.stamps.pop_front();
            } else {
                break;
            }
        }
    }
}
