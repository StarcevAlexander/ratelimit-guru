# ratelimit-guru

**Rate limiting for Rust** — token bucket, sliding window and GCRA algorithms, a per-key shared limiter, and manual-clock modes for deterministic tests. Zero dependencies.

## Install

```toml
[dependencies]
ratelimit-guru = "0.1"
```

## Token bucket

```rust,ignore
use ratelimit_guru::{ManualBucket, RateResult};

let mut bucket = ManualBucket::new(2, 1.0);
assert_eq!(bucket.check(), RateResult::Ok);
assert!(matches!(bucket.check(), RateResult::Throttled(_)));
bucket.advance(1000);
assert_eq!(bucket.check(), RateResult::Ok);
```

## What is covered

- **TokenBucket / ManualBucket**: capacity + refill-per-second bursts, cost-aware `try_take`, throttle verdicts with exact wait milliseconds, `elapse`/`advance` logical clocks.
- **SlidingWindow / ManualWindow**: timestamp deque with eviction at the window edge, wait computation from the oldest stamp.
- **Gcra**: Generic Cell Rate Algorithm with burst tolerance and paces-after-burst behavior.
- **KeyedLimiter**: isolated per-key buckets behind one entry point, shared logical clock advance, per-key token inspection.
