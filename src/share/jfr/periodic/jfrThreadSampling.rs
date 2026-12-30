/* Port of OpenJDK 25 HotSpot jfr/periodic/jfrThreadSampling */
pub struct JfrThreadSampling;
impl JfrThreadSampling {
    pub fn is_active() -> bool { false }
}
