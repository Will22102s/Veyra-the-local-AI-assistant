//! Deterministic test utilities for Veyra tests.
//!
//! The canonical `Clock` and `IdGenerator` ports are defined in M1-02
//! (`veyra-core::ports`). These M0 fakes provide deterministic time and sequential IDs
//! without wall-clock or randomness; they will implement the M1-02 ports when those
//! ports land. They are test utilities only and must never be used in production paths.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Maximum fake timestamp: 9999-12-31T23:59:59.999Z in milliseconds since the Unix epoch.
///
/// Chosen so the value is representable by `SystemTime` on every supported platform (the
/// Windows `FILETIME` range is much smaller than `u64::MAX` milliseconds).
const MAX_FAKE_MILLIS: u64 = 253_402_300_799_999;

/// A deterministic, thread-safe clock for tests.
#[derive(Debug)]
pub struct FakeClock {
    millis_since_epoch: AtomicU64,
}

impl FakeClock {
    /// Creates a clock set to `start`.
    ///
    /// Times before [`UNIX_EPOCH`] are clamped to the epoch; times after
    /// `9999-12-31T23:59:59.999Z` are clamped to that maximum so [`Self::now`] never
    /// panics on any supported platform.
    #[must_use]
    pub fn new(start: SystemTime) -> Self {
        Self {
            millis_since_epoch: AtomicU64::new(system_time_to_millis(start)),
        }
    }

    /// Returns the current fake time.
    #[must_use]
    pub fn now(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_millis(self.millis_since_epoch.load(Ordering::SeqCst))
    }

    /// Advances the fake clock by `duration`, saturating at the platform-safe maximum.
    pub fn advance(&self, duration: Duration) {
        let delta = u64::try_from(duration.as_millis())
            .unwrap_or(MAX_FAKE_MILLIS)
            .min(MAX_FAKE_MILLIS);
        let mut current = self.millis_since_epoch.load(Ordering::SeqCst);
        loop {
            let next = current.saturating_add(delta).min(MAX_FAKE_MILLIS);
            match self.millis_since_epoch.compare_exchange_weak(
                current,
                next,
                Ordering::SeqCst,
                Ordering::SeqCst,
            ) {
                Ok(_) => break,
                Err(observed) => current = observed,
            }
        }
    }

    /// Sets the fake clock to `time` using the same clamping rules as [`Self::new`].
    pub fn set(&self, time: SystemTime) {
        self.millis_since_epoch
            .store(system_time_to_millis(time), Ordering::SeqCst);
    }
}

fn system_time_to_millis(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH).map_or(0, |duration| {
        u64::try_from(duration.as_millis())
            .unwrap_or(MAX_FAKE_MILLIS)
            .min(MAX_FAKE_MILLIS)
    })
}

/// A deterministic sequential identifier generator for tests.
#[derive(Debug)]
pub struct FakeIdGenerator {
    prefix: String,
    next: AtomicU64,
}

impl FakeIdGenerator {
    /// Creates a generator that emits identifiers like `<prefix>_0000000000000001`.
    #[must_use]
    pub fn new(prefix: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
            next: AtomicU64::new(1),
        }
    }

    /// Returns the next deterministic identifier.
    ///
    /// These identifiers are for tests only and are not UUIDs or production IDs.
    #[must_use]
    pub fn next_id(&self) -> String {
        let value = self.next.fetch_add(1, Ordering::SeqCst);
        format!("{}_{value:016x}", self.prefix)
    }
}

#[cfg(test)]
mod tests {
    use super::{FakeClock, FakeIdGenerator};
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn fake_clock_is_deterministic_and_advances() {
        let start = UNIX_EPOCH + Duration::from_secs(1);
        let clock = FakeClock::new(start);
        assert_eq!(clock.now(), start);
        clock.advance(Duration::from_millis(250));
        assert_eq!(clock.now(), start + Duration::from_millis(250));
        let later = UNIX_EPOCH + Duration::from_secs(5);
        clock.set(later);
        assert_eq!(clock.now(), later);
    }

    #[test]
    fn fake_clock_clamps_pre_epoch_times() {
        let before_epoch = UNIX_EPOCH
            .checked_sub(Duration::from_secs(1))
            .unwrap_or(UNIX_EPOCH);
        let clock = FakeClock::new(before_epoch);
        assert_eq!(clock.now(), UNIX_EPOCH);
    }

    #[test]
    fn fake_clock_saturates_without_panicking() {
        let clock = FakeClock::new(UNIX_EPOCH);
        clock.advance(Duration::MAX);
        let maximum = UNIX_EPOCH + Duration::from_millis(super::MAX_FAKE_MILLIS);
        assert_eq!(clock.now(), maximum);
        clock.advance(Duration::from_secs(1));
        assert_eq!(clock.now(), maximum);
    }

    #[test]
    fn fake_id_generator_is_sequential_and_prefixed() {
        let generator = FakeIdGenerator::new("dev");
        assert_eq!(generator.next_id(), "dev_0000000000000001");
        assert_eq!(generator.next_id(), "dev_0000000000000002");
        assert_eq!(generator.next_id(), "dev_0000000000000003");
    }
}
