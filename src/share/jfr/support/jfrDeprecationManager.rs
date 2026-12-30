/* Port of OpenJDK 25 HotSpot jfr/support/jfrDeprecationManager */
pub struct JfrDeprecationManager;
impl JfrDeprecationManager {
    pub fn on_link(_caller: &str, _callee: &str, _for_removal: bool) {}
}
