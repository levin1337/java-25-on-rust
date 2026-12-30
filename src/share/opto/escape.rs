/*
 * Port of OpenJDK 25 HotSpot opto/escape (ConnectionGraph Escape Analysis)
 * (share/opto/escape.hpp / escape.cpp)
 */

/// ConnectionGraph escape lattice (`PointsToNode::EscapeState`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum C2EscapeState {
    UnknownEscape = 0,
    NoEscape = 1,
    ArgEscape = 2,
    GlobalEscape = 3,
}

/// Port of HotSpot C2 `ConnectionGraph`.
#[derive(Clone, Debug, Default)]
pub struct ConnectionGraph {
    pub node_states: Vec<(u32, C2EscapeState)>,
    pub has_candidates: bool,
}

impl ConnectionGraph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_escape_state(&mut self, node_id: u32, state: C2EscapeState) {
        if let Some(entry) = self.node_states.iter_mut().find(|(id, _)| *id == node_id) {
            if state > entry.1 {
                entry.1 = state;
            }
        } else {
            self.node_states.push((node_id, state));
        }
    }

    pub fn escape_state(&self, node_id: u32) -> C2EscapeState {
        self.node_states
            .iter()
            .find(|(id, _)| *id == node_id)
            .map(|&(_, s)| s)
            .unwrap_or(C2EscapeState::UnknownEscape)
    }
}
