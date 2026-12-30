/*
 * Port of OpenJDK 25 HotSpot ClassFileError
 * (share/classfile/classFileError.cpp)
 */

/// Structured `.class` format error (`ClassFormatError` / `UnsupportedClassVersionError`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClassFileError {
    pub exception_class: &'static str,
    pub message: String,
    pub class_name: String,
}

impl ClassFileError {
    pub fn class_format(class_name: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            exception_class: "java/lang/ClassFormatError",
            message: message.into(),
            class_name: class_name.into(),
        }
    }

    pub fn unsupported_version(class_name: impl Into<String>, major: u16, minor: u16) -> Self {
        Self {
            exception_class: "java/lang/UnsupportedClassVersionError",
            message: format!("class file version {major}.{minor} is not supported"),
            class_name: class_name.into(),
        }
    }

    pub fn truncated(class_name: impl Into<String>) -> Self {
        Self::class_format(class_name, "Truncated class file")
    }
}
