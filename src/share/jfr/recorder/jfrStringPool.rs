/* Port of OpenJDK 25 HotSpot jfr/recorder/stringpool/jfrStringPool */
use std::collections::HashMap;
#[derive(Clone, Debug, Default)]
pub struct JfrStringPool { pool: HashMap<String, u64> }
impl JfrStringPool {
    pub fn add(&mut self, s: &str) -> u64 {
        let next = (self.pool.len() + 1) as u64;
        *self.pool.entry(s.to_string()).or_insert(next)
    }
}
