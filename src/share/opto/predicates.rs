/* Port of OpenJDK 25 HotSpot opto/predicates (share/opto/predicates.{hpp,cpp}) */
use super::predicates_enums::ParsePredicateKind;
#[derive(Clone, Debug)]
pub struct LoopPredicateBlock {
    pub kind: ParsePredicateKind,
    pub entry_node_id: u32,
}
