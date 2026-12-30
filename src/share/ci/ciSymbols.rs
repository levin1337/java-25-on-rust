/*
 * Port of OpenJDK 25 HotSpot ciSymbols
 * (share/ci/ciSymbols.hpp / ciSymbols.cpp)
 */

/// Well-known symbol names used by C1/C2 (`ciSymbols`).
pub struct CiSymbols;

impl CiSymbols {
    pub const OBJECT_INITIALIZER_NAME: &'static str = "<init>";
    pub const CLASS_INITIALIZER_NAME: &'static str = "<clinit>";
    pub const JAVA_LANG_OBJECT: &'static str = "java/lang/Object";
    pub const JAVA_LANG_STRING: &'static str = "java/lang/String";
    pub const JAVA_LANG_CLASS: &'static str = "java/lang/Class";
    pub const JAVA_LANG_THROWABLE: &'static str = "java/lang/Throwable";
    pub const VOID_METHOD_SIGNATURE: &'static str = "()V";
}
