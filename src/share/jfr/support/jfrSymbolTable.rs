/* Port of OpenJDK 25 HotSpot jfr/support/jfrSymbolTable */
use std::collections::HashMap;
#[derive(Clone, Debug, Default)]
pub struct JfrSymbolTable { symbols: HashMap<String, u64> }
impl JfrSymbolTable {
    pub fn mark(&mut self, sym: &str) -> u64 {
        let next = (self.symbols.len() + 1) as u64;
        *self.symbols.entry(sym.to_string()).or_insert(next)
    }
}
