/* Port of OpenJDK 25 HotSpot jfr/periodic/jfrFinalizerStatisticsEvent */
use crate::share::services::finalizerService::{FinalizerEntry, FinalizerService};
pub struct JfrFinalizerStatisticsEvent;
impl JfrFinalizerStatisticsEvent {
    pub fn collect() -> Vec<FinalizerEntry> { FinalizerService::snapshot() }
}
