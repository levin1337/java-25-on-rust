/* Port of OpenJDK 25 HotSpot opto/predicates_enums (share/opto/predicates_enums.hpp) */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParsePredicateKind {
    Loop,
    ProfiledLoop,
    LoopLimitCheck,
    AutoVectorizationCheck,
}
