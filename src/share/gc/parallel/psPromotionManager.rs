/* Port of OpenJDK 25 HotSpot gc/parallel/psPromotionManager */
use super::psPromotionLAB::PSPromotionLAB;
#[derive(Clone, Debug, Default)]
pub struct PSPromotionManager { pub young_lab: PSPromotionLAB, pub old_lab: PSPromotionLAB, pub claimed_stack: Vec<usize> }
