/* Port of OpenJDK 25 HotSpot jfr/utilities/jfrPredicate */
pub trait JfrPredicate<T> { fn test(&self, item: &T) -> bool; }
