/* Port of OpenJDK 25 HotSpot jfr/utilities/jfrSet */
use std::collections::HashSet;
use std::hash::Hash;
#[derive(Clone, Debug)]
pub struct JfrSet<T> { set: HashSet<T> }
impl<T: Eq + Hash> Default for JfrSet<T> { fn default() -> Self { Self { set: HashSet::new() } } }
impl<T: Eq + Hash> JfrSet<T> {
    pub fn add(&mut self, v: T) -> bool { self.set.insert(v) }
    pub fn contains(&self, v: &T) -> bool { self.set.contains(v) }
}
