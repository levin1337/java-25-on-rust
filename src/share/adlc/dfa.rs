/* Port of HotSpot share/adlc/dfa.cpp (Instruction selection DFA generator) */
#[derive(Clone, Debug, Default)]
pub struct ProductionState {
    pub state_id: u32,
    pub cost: u32,
    pub rule_name: String,
}
