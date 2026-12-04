//! Rate limiting for Rust: token bucket, sliding window and GCRA
//! algorithms, a per-key shared limiter, and manual-clock modes for
//! deterministic tests. Zero dependencies.
//!
//! ```rust,ignore
//! use ratelimit_guru::{ManualBucket, RateResult};
//!
//! let mut bucket = ManualBucket::new(2, 1.0);
//! assert_eq!(bucket.check(), RateResult::Ok);
//! assert_eq!(bucket.check(), RateResult::Ok);
//! assert!(matches!(bucket.check(), RateResult::Throttled(_)));
//! bucket.advance(1000);
//! assert_eq!(bucket.check(), RateResult::Ok);
//! ```

pub mod bucket;
pub mod gcra;
pub mod keyed;
pub mod window;

pub use bucket::{ManualBucket, TokenBucket};
pub use gcra::Gcra;
pub use keyed::KeyedLimiter;
pub use window::{ManualWindow, SlidingWindow};

/// The verdict of a rate-limit check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateResult {
    /// The call is allowed.
    Ok,
    /// The call is throttled; carries the delay in milliseconds until a
    /// call would be allowed.
    Throttled(u64),
}

impl RateResult {
    /// Whether the call is allowed.
    pub fn is_ok(&self) -> bool {
        matches!(self, RateResult::Ok)
    }
}
