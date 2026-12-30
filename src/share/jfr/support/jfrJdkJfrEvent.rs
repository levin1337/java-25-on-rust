/* Port of OpenJDK 25 HotSpot jfr/support/jfrJdkJfrEvent */
pub struct JfrJdkJfrEvent;
impl JfrJdkJfrEvent { pub fn is_a(super_name: Option<&str>) -> bool { super_name == Some("jdk/internal/event/Event") } }
