/* Port of OpenJDK 25 HotSpot gc/serial/serialFullGC */
pub struct SerialFullGC;
impl SerialFullGC { pub fn invoke_at_safepoint(_clear_all_softrefs: bool) {} }
