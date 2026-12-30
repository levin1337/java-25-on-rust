/* Port of OpenJDK 25 HotSpot jfr/utilities/jfrRefCountPointer */
pub type JfrRefCountPointer<T> = std::sync::Arc<T>;
