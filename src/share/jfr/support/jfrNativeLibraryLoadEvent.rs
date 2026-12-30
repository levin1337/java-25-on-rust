/* Port of OpenJDK 25 HotSpot jfr/support/jfrNativeLibraryLoadEvent */
#[derive(Clone, Debug)]
pub struct JfrNativeLibraryLoadEvent { pub name: String, pub success: bool }
