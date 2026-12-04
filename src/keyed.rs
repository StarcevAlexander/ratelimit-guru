//! A per-key limiter: every key owns its own algorithm instance behind a
//! shared entry point.
use crate::RateResult;
use crate::bucket::ManualBucket;
use std::collections::BTreeMap;

/// Which algorithm a [`KeyedLimiter`] runs per key.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Algorithm {
    /// Token bucket: `capacity`, `refill_per_second`.
    TokenBucket {
        /// The burst capacity.
        capacity: u64,
        /// Refill tokens per second.
        refill_per_second: f64,
    },
}

/// Per-key manual-clock limiter backed by token buckets.
#[derive(Debug, Default)]
pub struct KeyedLimiter {
    algorithm: Option<Algorithm>,
    buckets: BTreeMap<String, ManualBucket>,
}

impl KeyedLimiter {
    /// A limiter running token buckets with the given parameters.
    pub fn token_bucket(capacity: u64, refill_per_second: f64) -> Self {
        Self {
            algorithm: Some(Algorithm::TokenBucket {
                capacity,
                refill_per_second,
            }),
            buckets: BTreeMap::new(),
        }
    }

    /// The keys that already own a bucket.
    pub fn keys(&self) -> Vec<&str> {
        self.buckets.keys().map(String::as_str).collect()
    }

    /// Checks `key`; creates its bucket on first use.
    pub fn check(&mut self, key: &str) -> RateResult {
        self.try_take(key, 1)
    }

    /// Takes `cost` tokens from `key`'s bucket.
    pub fn try_take(&mut self, key: &str, cost: u64) -> RateResult {
        let Some(algorithm) = self.algorithm else {
            return RateResult::Ok;
        };
        let bucket = self
            .buckets
            .entry(key.to_string())
            .or_insert_with(|| match algorithm {
                Algorithm::TokenBucket {
                    capacity,
                    refill_per_second,
                } => ManualBucket::new(capacity, refill_per_second),
            });
        bucket.try_take(cost)
    }

    /// Advances the shared logical clock of every bucket.
    pub fn advance(&mut self, milliseconds: u64) {
        for bucket in self.buckets.values_mut() {
            bucket.advance(milliseconds);
        }
    }

    /// Remaining tokens of `key`'s bucket (zero for unknown keys).
    pub fn tokens_of(&self, key: &str) -> f64 {
        self.buckets
            .get(key)
            .map(ManualBucket::tokens)
            .unwrap_or_default()
    }
}

impl KeyedLimiter {
    /// Сбрасывает корзину ключа в исходное (полное) состояние.
    pub fn reset(&mut self, key: &str) {
        self.buckets.remove(key);
    }

    /// Есть ли корзина у ключа.
    pub fn has(&self, key: &str) -> bool {
        self.buckets.contains_key(key)
    }
}
