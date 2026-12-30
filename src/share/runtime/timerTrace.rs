/*
 * Port of OpenJDK 25 HotSpot TraceTime (share/runtime/timerTrace.hpp / timerTrace.cpp)
 *
 * Scoped RAII block timer wrapping `ElapsedTimer` with optional accumulator
 * and log callback invocation on drop.
 */

use super::timer::ElapsedTimer;
use std::time::Duration;

/// Callback invoked when a `TraceTime` scope exits.
pub type TraceTimerLogFn = fn(&str, Duration);

/// HotSpot `TraceTime` — measures the elapsed wall time of a lexical scope.
pub struct TraceTime<'a> {
    active: bool,
    verbose: bool,
    timer: ElapsedTimer,
    accumulator: Option<&'a mut ElapsedTimer>,
    title: &'a str,
    log_fn: Option<TraceTimerLogFn>,
}

impl<'a> TraceTime<'a> {
    /// Creates a `TraceTime` that starts immediately if `doit` is true.
    pub fn new(title: &'a str, doit: bool) -> Self {
        let mut timer = ElapsedTimer::new();
        if doit {
            timer.start();
        }
        Self {
            active: doit,
            verbose: false,
            timer,
            accumulator: None,
            title,
            log_fn: None,
        }
    }

    /// Creates a `TraceTime` that accumulates its elapsed time into `accumulator`.
    pub fn with_accumulator(
        title: &'a str,
        accumulator: &'a mut ElapsedTimer,
        doit: bool,
        verbose: bool,
    ) -> Self {
        let mut timer = ElapsedTimer::new();
        if doit {
            timer.start();
            accumulator.start();
        }
        Self {
            active: doit,
            verbose,
            timer,
            accumulator: Some(accumulator),
            title,
            log_fn: None,
        }
    }

    /// Creates a `TraceTime` with a custom log callback invoked on drop.
    pub fn with_logger(title: &'a str, log_fn: TraceTimerLogFn) -> Self {
        let mut timer = ElapsedTimer::new();
        timer.start();
        Self {
            active: true,
            verbose: true,
            timer,
            accumulator: None,
            title,
            log_fn: Some(log_fn),
        }
    }

    #[inline]
    pub fn title(&self) -> &str {
        self.title
    }

    #[inline]
    pub fn is_active(&self) -> bool {
        self.active
    }

    #[inline]
    pub fn is_verbose(&self) -> bool {
        self.verbose
    }

    #[inline]
    pub fn elapsed(&self) -> Duration {
        self.timer.duration()
    }
}

impl Drop for TraceTime<'_> {
    fn drop(&mut self) {
        if self.active {
            self.timer.stop();
            if let Some(acc) = self.accumulator.as_deref_mut() {
                acc.stop();
            }
            if let Some(log_fn) = self.log_fn {
                log_fn(self.title, self.timer.duration());
            }
        }
    }
}
