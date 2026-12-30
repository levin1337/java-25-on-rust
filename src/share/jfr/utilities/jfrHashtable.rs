/* Port of OpenJDK 25 HotSpot jfr/utilities/jfrHashtable */
use std::collections::HashMap;
use std::hash::Hash;
#[derive(Clone, Debug)]
pub struct JfrHashtable<K, V> { map: HashMap<K, V> }
impl<K: Eq + Hash, V> Default for JfrHashtable<K, V> { fn default() -> Self { Self { map: HashMap::new() } } }
impl<K: Eq + Hash, V> JfrHashtable<K, V> {
    pub fn put(&mut self, k: K, v: V) { self.map.insert(k, v); }
    pub fn get(&self, k: &K) -> Option<&V> { self.map.get(k) }
}
