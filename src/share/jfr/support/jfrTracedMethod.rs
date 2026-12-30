/* Port of OpenJDK 25 HotSpot jfr/support/jfrTracedMethod */
#[derive(Clone, Debug)]
pub struct JfrTracedMethod { pub class_name: String, pub method_name: String, pub sig: String }
