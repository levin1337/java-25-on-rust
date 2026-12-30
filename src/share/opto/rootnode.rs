/* Port of OpenJDK 25 HotSpot opto/rootnode (share/opto/rootnode.{hpp,cpp}) */
/// Graph root & halt nodes (`RootNode`, `HaltNode`).
#[derive(Clone, Debug, Default)]
pub struct RootNode {
    pub exits: Vec<u32>,
}
impl RootNode {
    pub fn add_exit(&mut self, node_id: u32) {
        self.exits.push(node_id);
    }
}
