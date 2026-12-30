/* Port of OpenJDK 25 HotSpot gc/parallel/gcAdaptivePolicyCounters */
#[derive(Clone, Debug, Default)]
pub struct GCAdaptivePolicyCounters { pub minor_pause_old_slope: f64, pub major_pause_old_slope: f64 }
