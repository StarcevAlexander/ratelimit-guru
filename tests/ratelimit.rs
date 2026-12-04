use ratelimit_guru::{Gcra, KeyedLimiter, ManualBucket, ManualWindow, RateResult, SlidingWindow};

#[test]
fn manual_bucket_bursts_then_refills() {
    let mut bucket = ManualBucket::new(2, 1.0);
    assert_eq!(bucket.check(), RateResult::Ok);
    assert_eq!(bucket.check(), RateResult::Ok);
    assert!(matches!(bucket.check(), RateResult::Throttled(_)));
    bucket.advance(1000);
    assert_eq!(bucket.check(), RateResult::Ok);
    assert_eq!(bucket.tokens(), 0.0);
}

#[test]
fn bucket_reports_wait_milliseconds() {
    let mut bucket = ManualBucket::new(1, 2.0);
    assert_eq!(bucket.check(), RateResult::Ok);
    match bucket.check() {
        RateResult::Throttled(wait) => assert_eq!(wait, 500, "1 token at 2/s = 500ms"),
        other => panic!("expected throttle, got {other:?}"),
    }
}

#[test]
fn bucket_costs_take_more_than_one_token() {
    let mut bucket = ManualBucket::new(5, 1.0);
    assert_eq!(bucket.try_take(3), RateResult::Ok);
    assert_eq!(bucket.try_take(3), RateResult::Throttled(1000));
    assert_eq!(bucket.tokens(), 2.0);
}

#[test]
fn real_time_bucket_starts_full() {
    let mut bucket = ratelimit_guru::TokenBucket::new(3, 10.0);
    for _ in 0..3 {
        assert_eq!(bucket.check(), RateResult::Ok);
    }
    assert!(matches!(bucket.check(), RateResult::Throttled(_)));
    assert!(bucket.tokens() < 1.0);
}

#[test]
fn sliding_window_limits_within_window() {
    let mut window = ManualWindow::new(3, 1000);
    for _ in 0..3 {
        assert_eq!(window.check(), RateResult::Ok);
    }
    assert!(matches!(window.check(), RateResult::Throttled(_)));
    assert_eq!(window.stamps().len(), 3);
    window.advance(1001);
    assert_eq!(window.check(), RateResult::Ok);
    assert_eq!(window.stamps().len(), 1);
}

#[test]
fn real_time_sliding_window_evicts() {
    let mut window = SlidingWindow::new(2, 50);
    assert_eq!(window.check(), RateResult::Ok);
    assert_eq!(window.check(), RateResult::Ok);
    assert!(matches!(window.check(), RateResult::Throttled(_)));
    std::thread::sleep(std::time::Duration::from_millis(60));
    assert_eq!(window.count(), 0);
    assert_eq!(window.check(), RateResult::Ok);
}

#[test]
fn gcra_allows_burst_then_paces() {
    let mut gcra = Gcra::new(10.0, 3);
    for _ in 0..4 {
        assert_eq!(
            gcra.check(),
            RateResult::Ok,
            "burst of 3 + first paced call"
        );
    }
    assert!(matches!(gcra.check(), RateResult::Throttled(_)));
    gcra.advance(200);
    assert_eq!(gcra.check(), RateResult::Ok);
}

#[test]
fn keyed_limiter_isolates_keys() {
    let mut limiter = KeyedLimiter::token_bucket(2, 1.0);
    assert_eq!(limiter.check("a"), RateResult::Ok);
    assert_eq!(limiter.check("a"), RateResult::Ok);
    assert!(matches!(limiter.check("a"), RateResult::Throttled(_)));
    assert_eq!(limiter.check("b"), RateResult::Ok, "key b owns its bucket");
    assert_eq!(limiter.tokens_of("a"), 0.0);
    assert_eq!(limiter.keys(), vec!["a", "b"]);
    limiter.advance(1000);
    assert_eq!(limiter.tokens_of("a"), 1.0);
}

#[test]
fn keyed_reset_and_has() {
    let mut limiter = KeyedLimiter::token_bucket(1, 1.0);
    assert!(!limiter.has("api"));
    assert_eq!(limiter.check("api"), RateResult::Ok);
    assert!(limiter.has("api"));
    assert!(matches!(limiter.check("api"), RateResult::Throttled(_)));
    limiter.reset("api");
    assert!(!limiter.has("api"));
    assert_eq!(limiter.check("api"), RateResult::Ok);
}
