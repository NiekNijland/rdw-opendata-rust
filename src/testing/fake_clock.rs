use std::sync::Mutex;

use crate::resilience::{Clock, ClockFuture};

/// [`Clock`] that records the requested sleeps instead of sleeping.
#[derive(Debug)]
pub struct FakeClock {
    sleep_calls: Mutex<Vec<u64>>,
    now: Mutex<f64>,
}

impl Default for FakeClock {
    fn default() -> Self {
        Self::starting_at(1_700_000_000.0)
    }
}

impl FakeClock {
    /// Creates a clock without recorded sleeps.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a clock that reports the given unix time in seconds.
    pub fn starting_at(now: f64) -> Self {
        Self {
            sleep_calls: Mutex::default(),
            now: Mutex::new(now),
        }
    }

    /// Sets the unix time in seconds reported by [`Clock::now`].
    pub fn set_now(&self, now: f64) {
        *self
            .now
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = now;
    }

    /// The recorded sleeps in milliseconds, in call order.
    pub fn sleep_calls(&self) -> Vec<u64> {
        self.sleep_calls
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

impl Clock for FakeClock {
    fn sleep_milliseconds(&self, milliseconds: u64) -> ClockFuture<'_> {
        self.sleep_calls
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(milliseconds);
        *self
            .now
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) += milliseconds as f64 / 1000.0;
        Box::pin(async {})
    }

    fn now(&self) -> f64 {
        *self
            .now
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
