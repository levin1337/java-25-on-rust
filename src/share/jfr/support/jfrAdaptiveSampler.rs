/* Port of OpenJDK 25 HotSpot jfr/support/jfrAdaptiveSampler */
#[derive(Clone, Debug)]
pub struct JfrAdaptiveSampler {
    pub sample_points_per_window: usize,
    pub window_duration_ms: u64,
    pub sampled_count: usize,
}
impl JfrAdaptiveSampler {
    pub fn new(sample_points_per_window: usize, window_duration_ms: u64) -> Self {
        Self { sample_points_per_window, window_duration_ms, sampled_count: 0 }
    }
    pub fn sample(&mut self) -> bool {
        if self.sampled_count < self.sample_points_per_window {
            self.sampled_count += 1;
            true
        } else {
            false
        }
    }
}
