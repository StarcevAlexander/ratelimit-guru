//! Token bucket: capacity tokens, refill per second, burstable bursts.
use crate::RateResult;
use std::time::Instant;

/// A classic token bucket over a real-time clock.
pub struct TokenBucket {
    capacity: f64,
    refill_per_second: f64,
    tokens: f64,
    last: Instant,
}

impl TokenBucket {
    /// A bucket with `capacity` tokens refilled at `refill_per_second`.
    pub fn new(capacity: u64, refill_per_second: f64) -> Self {
        Self {
            capacity: capacity as f64,
            refill_per_second,
            tokens: capacity as f64,
            last: Instant::now(),
        }
    }

    /// Takes `cost` tokens; returns [`RateResult::Throttled`] with the wait
    /// in milliseconds when the bucket is short.
    pub fn try_take(&mut self, cost: u64) -> RateResult {
        self.refill();
        let cost = cost as f64;
        if self.tokens >= cost {
            self.tokens -= cost;
            return RateResult::Ok;
        }
        let missing = cost - self.tokens;
        let wait_ms = (missing / self.refill_per_second * 1000.0).ceil() as u64;
        RateResult::Throttled(wait_ms)
    }

    /// Takes one token.
    pub fn check(&mut self) -> RateResult {
        self.try_take(1)
    }

    /// Advances time logically: drops the needed tokens instantly and
    /// moves the refill anchor forward.
    pub fn elapse(&mut self, milliseconds: u64) {
        self.refill();
        let elapsed = milliseconds as f64 / 1000.0 * self.refill_per_second;
        self.tokens = (self.tokens + elapsed).min(self.capacity);
        self.last = Instant::now();
    }

    /// The tokens currently in the bucket after refill.
    pub fn tokens(&mut self) -> f64 {
        self.refill();
        self.tokens
    }

    fn refill(&mut self) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last).as_secs_f64();
        if elapsed > 0.0 {
            self.tokens = (self.tokens + elapsed * self.refill_per_second).min(self.capacity);
        }
        self.last = now;
    }
}

/// Manual-clock bucket for deterministic tests: `advance` moves time.
#[derive(Debug)]
pub struct ManualBucket {
    capacity: f64,
    refill_per_second: f64,
    tokens: f64,
    now: u64,
}

impl ManualBucket {
    /// A manual bucket starting full at time zero.
    pub fn new(capacity: u64, refill_per_second: f64) -> Self {
        Self {
            capacity: capacity as f64,
            refill_per_second,
            tokens: capacity as f64,
            now: 0,
        }
    }

    /// Moves the logical clock forward.
    pub fn advance(&mut self, milliseconds: u64) {
        let elapsed = milliseconds as f64 / 1000.0 * self.refill_per_second;
        self.tokens = (self.tokens + elapsed).min(self.capacity);
        self.now += milliseconds;
    }

    /// Takes `cost` tokens at the current logical time.
    pub fn try_take(&mut self, cost: u64) -> RateResult {
        let cost = cost as f64;
        if self.tokens >= cost {
            self.tokens -= cost;
            return RateResult::Ok;
        }
        let missing = cost - self.tokens;
        let wait_ms = (missing / self.refill_per_second * 1000.0).ceil() as u64;
        RateResult::Throttled(wait_ms)
    }

    /// Takes one token at the current logical time.
    pub fn check(&mut self) -> RateResult {
        self.try_take(1)
    }

    /// The tokens currently in the bucket.
    pub fn tokens(&self) -> f64 {
        self.tokens
    }

    /// The logical clock in milliseconds.
    pub fn now(&self) -> u64 {
        self.now
    }
}
