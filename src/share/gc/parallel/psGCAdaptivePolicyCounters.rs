/* Port of OpenJDK 25 HotSpot gc/parallel/psGCAdaptivePolicyCounters */
#[derive(Clone, Debug, Default)]
pub struct PSGCAdaptivePolicyCounters { pub eden_size: usize, pub promo_size: usize }
