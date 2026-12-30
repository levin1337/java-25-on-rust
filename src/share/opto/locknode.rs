/* Port of OpenJDK 25 HotSpot opto/locknode (BoxLock/FastLock/FastUnlock) */
#[derive(Clone, Debug)]
pub struct BoxLockNodeInfo {
    pub id: u32,
    pub stack_slot: i32,
    pub is_eliminated: bool,
}
