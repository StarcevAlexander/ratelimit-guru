//! GCRA (Generic Cell Rate Algorithm): a theoretically-precise leaky
//! bucket expressed through a targeting rate and burst tolerance.
use crate::RateResult;

/// A GCRA limiter over a manual clock.
///
/// `rate_per_second` is the steady-state rate; `burst` is how many
/// additional calls may arrive back-to-back before throttling starts.
#[derive(Debug)]
pub struct Gcra {
    /// Milliseconds per call at the targeting rate.
    increment_ms: f64,
    /// Burst tolerance in milliseconds.
    burst_ms: f64,
    /// The theoretical arrival time (milliseconds).
    tat: Option<f64>,
    /// The logical clock in milliseconds.
    now_ms: f64,
}

impl Gcra {
    /// A limiter allowing `rate_per_second` steady calls with `burst`
    /// back-to-back tolerance.
    pub fn new(rate_per_second: f64, burst: u64) -> Self {
        Self {
            increment_ms: 1000.0 / rate_per_second,
            burst_ms: burst as f64 * 1000.0 / rate_per_second,
            tat: None,
            now_ms: 0.0,
        }
    }

    /// Moves the logical clock forward in milliseconds.
    pub fn advance(&mut self, milliseconds: u64) {
        self.now_ms += milliseconds as f64;
    }

    /// Checks one call at the current logical time.
    pub fn check(&mut self) -> RateResult {
        self.try_take(1)
    }

    /// Checks `cost` calls at once (a burst of `cost` units).
    pub fn try_take(&mut self, cost: u64) -> RateResult {
        let now = self.now_ms;
        let tat = self.tat.unwrap_or(now);
        let allow_at = tat - self.burst_ms;
        if now < allow_at {
            let wait_ms = ((allow_at - now) / 1.0).ceil() as u64;
            return RateResult::Throttled(wait_ms);
        }
        self.tat = Some(now.max(tat) + self.increment_ms * cost as f64);
        RateResult::Ok
    }

    /// The theoretical arrival time in milliseconds, when armed.
    pub fn tat_ms(&self) -> Option<f64> {
        self.tat
    }

    /// The burst tolerance in milliseconds.
    pub fn burst_ms(&self) -> f64 {
        self.burst_ms
    }
}
