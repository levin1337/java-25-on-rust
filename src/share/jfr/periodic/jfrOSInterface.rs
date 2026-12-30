/* Port of OpenJDK 25 HotSpot jfr/periodic/jfrOSInterface */
pub struct JfrOSInterface;
impl JfrOSInterface {
    pub fn cpu_count() -> usize {
        std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
    }
}
